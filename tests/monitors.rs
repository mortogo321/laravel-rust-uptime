use app::events::MonitorUpdated;
use app::http::handlers::monitors;
use app::models::{Check, Incident, Monitor, User};
use laravel::event;
use laravel::testing::prelude::*;

const VALID_FORM: [(&str, &str); 7] = [
    ("name", "Marketing site"),
    ("url", "https://example.com/health"),
    ("interval_seconds", "60"),
    ("timeout_seconds", "10"),
    ("failure_threshold", "2"),
    ("escalation_email", "oncall@example.com"),
    ("escalate_after_minutes", "15"),
];

/// A complete monitor form with the given fields replaced.
fn form(overrides: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
    VALID_FORM
        .iter()
        .map(|&(key, value)| {
            let value = overrides
                .iter()
                .find(|(field, _)| *field == key)
                .map_or(value, |&(_, value)| value);

            (key, value)
        })
        .collect()
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/monitors").await.assert_redirect_to("/login");
    app.get("/monitors/create").await.assert_redirect_to("/login");
    app.post("/monitors").form(form(&[])).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_only_see_their_own_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().for_(Monitor::user, &user).create().await?;
    Monitor::factory().create().await?;

    app.get("/monitors")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Index")
        .has_count("monitors", 1)
        .equals("monitors.0.id", monitor.id);

    Ok(())
}

#[laravel::test]
async fn users_can_create_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let response = app.post("/monitors").acting_as(&user).form(form(&[])).await;

    let monitor = Monitor::first_where(Monitor::user_id.eq(user.id))
        .await?
        .expect("the monitor was created");

    response
        .assert_redirect_to(route!(monitors::show, &monitor)?)
        .assert_session_has("status", "Monitor created. The first check runs shortly.");

    app.assert_database_has(
        "monitors",
        json!({
            "id": monitor.id,
            "user_id": user.id,
            "name": "Marketing site",
            "url": "https://example.com/health",
            "interval_seconds": 60,
            "timeout_seconds": 10,
            "failure_threshold": 2,
            "escalation_email": "oncall@example.com",
            "escalate_after_minutes": 15,
            "status": "pending",
            "paused_at": null,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn monitors_require_valid_settings(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/monitors")
        .acting_as(&user)
        .form(form(&[
            ("url", "not a url"),
            ("interval_seconds", "5"),
            ("failure_threshold", "0"),
            ("escalation_email", "not-an-email"),
        ]))
        .await
        .assert_invalid(&["url", "interval_seconds", "failure_threshold", "escalation_email"]);

    app.assert_database_count("monitors", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_view_their_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().down().for_(Monitor::user, &user).create().await?;
    Check::factory()
        .count(2)
        .for_(Check::monitor, &monitor)
        .create()
        .await?;
    let incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    app.get(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Show")
        .equals("monitor.id", monitor.id)
        .equals("monitor.open_incident.id", incident.id)
        .has_count("checks", 2)
        .has_count("incidents", 1);

    app.get(format!("/monitors/{}/edit", monitor.id))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Monitors/Edit")
        .equals("monitor.id", monitor.id);

    Ok(())
}

#[laravel::test]
async fn users_cannot_access_other_users_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().create().await?;
    let url = format!("/monitors/{}", monitor.id);

    app.get(&url).acting_as(&user).await.assert_not_found();
    app.get(format!("{url}/edit")).acting_as(&user).await.assert_not_found();
    // Authorization runs before validation, so an empty form still gets a 404.
    app.put(&url).acting_as(&user).await.assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();

    app.assert_model_exists(&monitor).await;

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_monitors(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().for_(Monitor::user, &user).create().await?;

    app.put(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .form(form(&[("name", "Status page"), ("interval_seconds", "300")]))
        .await
        .assert_redirect_to(route!(monitors::show, &monitor)?)
        .assert_session_has("status", "Monitor updated.");

    app.assert_database_has(
        "monitors",
        json!({ "id": monitor.id, "name": "Status page", "interval_seconds": 300 }),
    )
    .await;

    events.assert_dispatched_where::<MonitorUpdated>(|event| event.monitor_id == monitor.id);

    Ok(())
}

#[laravel::test]
async fn updates_are_validated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().for_(Monitor::user, &user).create().await?;

    app.put(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .form(form(&[("url", "not a url"), ("timeout_seconds", "31")]))
        .await
        .assert_invalid(&["url", "timeout_seconds"]);

    app.assert_database_has("monitors", json!({ "id": monitor.id, "url": monitor.url.as_str() }))
        .await;

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().for_(Monitor::user, &user).create().await?;

    app.delete(format!("/monitors/{}", monitor.id))
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(monitors::index)?)
        .assert_session_has("status", "Monitor deleted.");

    app.assert_model_missing(&monitor).await;

    Ok(())
}
