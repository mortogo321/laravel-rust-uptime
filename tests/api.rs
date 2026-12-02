use app::models::{Incident, Monitor, User};
use app::support::ApiTokens;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn the_api_requires_a_valid_token(app: Application) {
    app.get("/api/monitors").await.assert_unauthorized();
    app.get("/api/monitors")
        .token("not-a-real-token")
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn the_api_lists_only_the_users_monitors(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let token = ApiTokens::issue(&mut user).await?;
    Monitor::factory().count(2).for_(Monitor::user, &user).create().await?;
    Monitor::factory().create().await?;

    app.get("/api/monitors")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_count_at("data", 2)
        .assert_json_path("data.0.user_id", user.id)
        .assert_json_path("data.1.user_id", user.id);

    Ok(())
}

#[laravel::test]
async fn the_api_shows_a_monitor_with_its_open_incident(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let token = ApiTokens::issue(&mut user).await?;
    let monitor = Monitor::factory().down().for_(Monitor::user, &user).create().await?;
    let incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;

    app.get(format!("/api/monitors/{}", monitor.id))
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("id", monitor.id)
        .assert_json_path("status", "down")
        .assert_json_path("open_incident.id", incident.id);

    Ok(())
}

#[laravel::test]
async fn the_api_hides_other_users_monitors_and_incidents(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let token = ApiTokens::issue(&mut user).await?;
    let incident = Incident::factory().create().await?;

    app.get(format!("/api/monitors/{}", incident.monitor_id))
        .token(&token)
        .await
        .assert_not_found();
    app.post(format!("/api/incidents/{}/acknowledgement", incident.id))
        .token(&token)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn incidents_can_be_acknowledged_through_the_api(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let token = ApiTokens::issue(&mut user).await?;
    let monitor = Monitor::factory().down().for_(Monitor::user, &user).create().await?;
    let mut incident = Incident::factory().for_(Incident::monitor, &monitor).create().await?;
    let url = format!("/api/incidents/{}/acknowledgement", incident.id);

    app.post(&url)
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("id", incident.id);

    incident.refresh().await?;
    assert!(incident.is_acknowledged());

    app.post(&url).token(&token).await.assert_forbidden();

    Ok(())
}
