use app::events::MonitorUpdated;
use app::http::handlers::monitors;
use app::models::{Monitor, User};
use laravel::event;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_pause_their_monitors(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let user = User::factory().create().await?;
    let mut monitor = Monitor::factory().up().for_(Monitor::user, &user).create().await?;

    app.post(format!("/monitors/{}/pause", monitor.id))
        .acting_as(&user)
        .from(&route!(monitors::show, &monitor)?)
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Monitor paused.");

    monitor.refresh().await?;
    assert!(monitor.is_paused());
    events.assert_dispatched_where::<MonitorUpdated>(|event| event.monitor_id == monitor.id);

    Ok(())
}

#[laravel::test]
async fn resumed_monitors_are_checked_right_away(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let user = User::factory().create().await?;
    let mut monitor = Monitor::factory()
        .paused()
        .state(|monitor, _| monitor.next_check_at(laravel::now().plus(1.hours())))
        .for_(Monitor::user, &user)
        .create()
        .await?;

    app.delete(format!("/monitors/{}/pause", monitor.id))
        .acting_as(&user)
        .from(&route!(monitors::show, &monitor)?)
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Monitor resumed.");

    monitor.refresh().await?;
    assert!(!monitor.is_paused());

    let due = Monitor::query().filter(Monitor::due()).get().await?;
    assert!(
        due.iter().any(|due| due.id == monitor.id),
        "the resumed monitor should be due"
    );

    events.assert_dispatched_where::<MonitorUpdated>(|event| event.monitor_id == monitor.id);

    Ok(())
}

#[laravel::test]
async fn users_cannot_pause_other_users_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut monitor = Monitor::factory().create().await?;
    let url = format!("/monitors/{}/pause", monitor.id);

    app.post(&url).acting_as(&user).await.assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();

    monitor.refresh().await?;
    assert!(!monitor.is_paused());

    Ok(())
}
