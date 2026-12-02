use app::http::handlers::monitors;
use app::mail::IncidentEscalated;
use app::models::{Incident, Monitor, User};
use app::workflows::EscalateIncident;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn owners_can_acknowledge_open_incidents(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().down().for_(Monitor::user, &user).create().await?;
    let mut incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    app.post(format!("/incidents/{}/acknowledgement", incident.id))
        .acting_as(&user)
        .from(&route!(monitors::show, &monitor)?)
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Incident acknowledged. Escalation stopped.");

    incident.refresh().await?;
    assert!(incident.is_acknowledged());

    Ok(())
}

#[laravel::test]
async fn acknowledging_an_incident_stops_its_escalation(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().down().for_(Monitor::user, &user).create().await?;
    let incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    let run = app
        .workflow(EscalateIncident {
            incident_id: incident.id,
        })
        .await;
    run.assert_waiting_for(EscalateIncident::updates(incident.id));

    app.post(format!("/incidents/{}/acknowledgement", incident.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.travel(monitor.escalate_after_minutes.minutes());

    run.advance()
        .await
        .assert_step_not_ran("escalate to level 1")
        .assert_completed();

    mail.assert_not_sent::<IncidentEscalated>();

    Ok(())
}

#[laravel::test]
async fn users_cannot_acknowledge_other_users_incidents(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mut incident = Incident::factory().create().await?;

    app.post(format!("/incidents/{}/acknowledgement", incident.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    incident.refresh().await?;
    assert!(!incident.is_acknowledged());

    Ok(())
}

#[laravel::test]
async fn handled_incidents_cannot_be_acknowledged(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().down().for_(Monitor::user, &user).create().await?;
    let acknowledged = Incident::factory()
        .acknowledged()
        .for_(Incident::monitor, &monitor)
        .create()
        .await?;
    let resolved = Incident::factory()
        .resolved()
        .for_(Incident::monitor, &monitor)
        .create()
        .await?;

    for incident in [&acknowledged, &resolved] {
        app.post(format!("/incidents/{}/acknowledgement", incident.id))
            .acting_as(&user)
            .await
            .assert_forbidden();
    }

    Ok(())
}

#[laravel::test]
async fn guests_cannot_acknowledge_incidents(app: Application) -> laravel::Result<()> {
    let incident = Incident::factory().create().await?;

    app.post(format!("/incidents/{}/acknowledgement", incident.id))
        .await
        .assert_redirect_to("/login");

    Ok(())
}
