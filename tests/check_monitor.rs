use app::events::{IncidentOpened, IncidentResolved, MonitorUpdated};
use app::jobs::CheckMonitor;
use app::models::{Check, Incident, Monitor, MonitorStatus};
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel::{event, queue};

#[laravel::test]
async fn healthy_responses_mark_the_monitor_up(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 200);
    let events = event::fake();
    let mut monitor = Monitor::factory().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    monitor.refresh().await?;
    assert_eq!(monitor.status, MonitorStatus::Up);
    assert_eq!(monitor.consecutive_failures, 0);
    assert!(monitor.last_checked_at.is_some());

    app.assert_database_has(
        "checks",
        json!({ "monitor_id": monitor.id, "is_up": true, "status_code": 200, "error": null }),
    )
    .await;
    app.assert_database_count("incidents", 0).await;

    events.assert_dispatched_where::<MonitorUpdated>(|event| event.monitor_id == monitor.id);
    events.assert_not_dispatched::<IncidentOpened>();

    Ok(())
}

#[laravel::test]
async fn failures_below_the_threshold_do_not_open_an_incident(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 503);
    let events = event::fake();
    let mut monitor = Monitor::factory().up().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    monitor.refresh().await?;
    assert_eq!(monitor.status, MonitorStatus::Up);
    assert_eq!(monitor.consecutive_failures, 1);

    app.assert_database_has(
        "checks",
        json!({ "monitor_id": monitor.id, "is_up": false, "status_code": 503, "error": "HTTP 503" }),
    )
    .await;
    app.assert_database_count("incidents", 0).await;

    events.assert_not_dispatched::<IncidentOpened>();

    Ok(())
}

#[laravel::test]
async fn reaching_the_failure_threshold_opens_an_incident(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 503);
    let events = event::fake();
    let mut monitor = Monitor::factory()
        .up()
        .state(|monitor, _| monitor.consecutive_failures(1))
        .create()
        .await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    monitor.refresh().await?;
    assert_eq!(monitor.status, MonitorStatus::Down);
    assert_eq!(monitor.consecutive_failures, 2);

    let incident = Incident::first_where(Incident::monitor_id.eq(monitor.id))
        .await?
        .expect("an incident was opened");
    assert_eq!(incident.cause, "HTTP 503");
    assert!(!incident.is_resolved());

    events.assert_dispatched_where::<IncidentOpened>(|event| event.incident_id == incident.id);

    Ok(())
}

#[laravel::test]
async fn monitors_that_are_already_down_keep_a_single_incident(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 503);
    let events = event::fake();
    let mut monitor = Monitor::factory().down().create().await?;
    Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    monitor.refresh().await?;
    assert_eq!(monitor.status, MonitorStatus::Down);
    assert_eq!(monitor.consecutive_failures, 3);

    app.assert_database_count("incidents", 1).await;
    events.assert_not_dispatched::<IncidentOpened>();

    Ok(())
}

#[laravel::test]
async fn recovery_resolves_the_open_incident(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 200);
    let events = event::fake();
    let mut monitor = Monitor::factory().down().create().await?;
    let mut incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    monitor.refresh().await?;
    assert_eq!(monitor.status, MonitorStatus::Up);
    assert_eq!(monitor.consecutive_failures, 0);

    incident.refresh().await?;
    assert!(incident.is_resolved());

    events.assert_dispatched_where::<IncidentResolved>(|event| event.incident_id == incident.id);

    Ok(())
}

#[laravel::test]
async fn connection_failures_count_as_downtime(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", client::failed_connection());
    let events = event::fake();
    let mut monitor = Monitor::factory()
        .up()
        .state(|monitor, _| monitor.failure_threshold(1))
        .create()
        .await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    monitor.refresh().await?;
    assert_eq!(monitor.status, MonitorStatus::Down);

    let check = Check::first_where(Check::monitor_id.eq(monitor.id))
        .await?
        .expect("a check was recorded");
    assert!(!check.is_up);
    assert_eq!(check.status_code, None);
    assert!(check.error.is_some());

    events.assert_dispatched::<IncidentOpened>();

    Ok(())
}

#[laravel::test]
async fn paused_and_deleted_monitors_are_skipped(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let monitor = Monitor::factory().paused().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();
    app.job(CheckMonitor { monitor_id: i64::MAX }).await.assert_succeeded();

    http.assert_nothing_sent();
    app.assert_database_count("checks", 0).await;

    Ok(())
}

#[laravel::test]
async fn due_monitors_are_queued_and_rescheduled(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let due = Monitor::factory()
        .state(|monitor, _| monitor.next_check_at(laravel::now().minus(1.minutes())))
        .create()
        .await?;
    Monitor::factory()
        .state(|monitor, _| monitor.next_check_at(laravel::now().plus(1.hours())))
        .create()
        .await?;
    Monitor::factory()
        .paused()
        .state(|monitor, _| monitor.next_check_at(laravel::now().minus(1.minutes())))
        .create()
        .await?;

    CheckMonitor::dispatch_due().await?;

    queue.assert_pushed_times::<CheckMonitor>(1);
    queue.assert_pushed_where::<CheckMonitor>(|job| job.monitor_id == due.id);

    let still_due = Monitor::query().filter(Monitor::due()).get().await?;
    assert!(still_due.is_empty(), "the queued monitor should be rescheduled");

    Ok(())
}
