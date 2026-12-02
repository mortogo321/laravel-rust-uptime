use app::events::{IncidentOpened, IncidentResolved};
use app::mail::{IncidentEscalated, MonitorDown, MonitorRecovered};
use app::models::{Incident, Monitor, User};
use app::workflows::{EscalateIncident, IncidentUpdate};
use laravel::testing::prelude::*;
use laravel::{mail, workflow};

const ONCALL: &str = "oncall@example.com";

async fn down_monitor_with_oncall(owner: &User) -> laravel::Result<Monitor> {
    Monitor::factory()
        .down()
        .state(|monitor, _| monitor.escalation_email(ONCALL))
        .for_(Monitor::user, owner)
        .create()
        .await
}

#[laravel::test]
async fn new_incidents_page_the_owner_and_wait(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let monitor = down_monitor_with_oncall(&user).await?;
    let incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    let run = app
        .workflow(EscalateIncident {
            incident_id: incident.id,
        })
        .await;

    run.assert_step_ran("page the owner");
    run.assert_waiting_for(EscalateIncident::updates(incident.id));
    mail.assert_sent_where::<MonitorDown>(|sent| sent.has_to(user.email.as_str()));
    mail.assert_not_sent::<IncidentEscalated>();

    Ok(())
}

#[laravel::test]
async fn acknowledged_incidents_are_not_escalated(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let monitor = down_monitor_with_oncall(&user).await?;
    let incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    let run = app
        .workflow(EscalateIncident {
            incident_id: incident.id,
        })
        .await;

    run.resume(
        EscalateIncident::updates(incident.id),
        IncidentUpdate::Acknowledged { user_id: user.id },
    )
    .await
    .assert_step_not_ran("escalate to level 1")
    .assert_completed();

    mail.assert_not_sent::<IncidentEscalated>();

    Ok(())
}

#[laravel::test]
async fn resolved_updates_stop_the_escalation(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let monitor = down_monitor_with_oncall(&user).await?;
    let incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    let run = app
        .workflow(EscalateIncident {
            incident_id: incident.id,
        })
        .await;

    run.resume(EscalateIncident::updates(incident.id), IncidentUpdate::Resolved)
        .await
        .assert_step_not_ran("escalate to level 1")
        .assert_completed();

    mail.assert_not_sent::<IncidentEscalated>();

    Ok(())
}

#[laravel::test]
async fn unacknowledged_incidents_escalate_to_the_escalation_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let monitor = down_monitor_with_oncall(&user).await?;
    let mut incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    let run = app
        .workflow(EscalateIncident {
            incident_id: incident.id,
        })
        .await;

    app.travel(monitor.escalate_after_minutes.minutes());
    run.advance().await.assert_step_ran("escalate to level 1");

    run.assert_waiting_for(EscalateIncident::updates(incident.id));
    mail.assert_sent_where::<IncidentEscalated>(|sent| sent.has_to(ONCALL) && sent.mailable().level == 1);

    incident.refresh().await?;
    assert_eq!(incident.escalation_level, 1);

    Ok(())
}

#[laravel::test]
async fn escalation_falls_back_to_the_owner(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().down().for_(Monitor::user, &user).create().await?;
    let incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    let run = app
        .workflow(EscalateIncident {
            incident_id: incident.id,
        })
        .await;

    app.travel(monitor.escalate_after_minutes.minutes());
    run.advance().await.assert_step_ran("escalate to level 1");

    mail.assert_sent_where::<IncidentEscalated>(|sent| sent.has_to(user.email.as_str()));

    Ok(())
}

#[laravel::test]
async fn escalation_stops_after_the_final_level(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let monitor = down_monitor_with_oncall(&user).await?;
    let mut incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    let run = app
        .workflow(EscalateIncident {
            incident_id: incident.id,
        })
        .await;

    for _ in 1..=3 {
        app.travel(monitor.escalate_after_minutes.minutes());
        run.advance().await;
    }

    run.assert_step_ran("escalate to level 3");
    run.assert_completed();
    mail.assert_sent_times::<IncidentEscalated>(3);

    incident.refresh().await?;
    assert_eq!(incident.escalation_level, 3);

    Ok(())
}

#[laravel::test]
async fn incidents_resolved_before_paging_send_nothing(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let incident = Incident::factory().resolved().create().await?;

    let run = app
        .workflow(EscalateIncident {
            incident_id: incident.id,
        })
        .await;

    run.assert_completed();
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn opened_incidents_start_an_escalation(_app: Application) -> laravel::Result<()> {
    let workflows = workflow::fake();
    let incident = Incident::factory().create().await?;

    IncidentOpened {
        incident_id: incident.id,
    }
    .dispatch()
    .await?;

    workflows.assert_started_where::<EscalateIncident>(|run| run.incident_id == incident.id);

    Ok(())
}

#[laravel::test]
async fn resolved_incidents_email_the_owner(_app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().up().for_(Monitor::user, &user).create().await?;
    let incident = Incident::factory()
        .resolved()
        .for_(Incident::monitor, &monitor)
        .create()
        .await?;

    IncidentResolved {
        incident_id: incident.id,
    }
    .dispatch()
    .await?;

    mail.assert_queued_where::<MonitorRecovered>(|queued| queued.has_to(user.email.as_str()));

    Ok(())
}
