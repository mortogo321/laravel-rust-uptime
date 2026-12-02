use app::models::User;
use app::support::ApiTokens;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_manage_api_tokens(app: Application) {
    app.get("/settings/api-token").await.assert_redirect_to("/login");
    app.post("/settings/api-token").await.assert_redirect_to("/login");
    app.delete("/settings/api-token").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_settings_page_shows_whether_a_token_exists(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;

    app.get("/settings/api-token")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/ApiToken")
        .equals("hasToken", false);

    ApiTokens::issue(&mut user).await?;

    app.get("/settings/api-token")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("hasToken", true);

    Ok(())
}

#[laravel::test]
async fn users_can_generate_an_api_token(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;

    app.post("/settings/api-token")
        .acting_as(&user)
        .from("/settings/api-token")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/ApiToken")
        .has_flash("token");

    user.refresh().await?;
    assert!(user.api_token.is_some());

    Ok(())
}

#[laravel::test]
async fn regenerating_a_token_invalidates_the_old_one(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let old_token = ApiTokens::issue(&mut user).await?;

    app.post("/settings/api-token").acting_as(&user).await.assert_redirect();

    app.get("/api/monitors").token(&old_token).await.assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn users_can_revoke_their_api_token(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let token = ApiTokens::issue(&mut user).await?;

    app.delete("/settings/api-token")
        .acting_as(&user)
        .from("/settings/api-token")
        .await
        .assert_redirect_back()
        .assert_session_has("status", "API token revoked.");

    app.assert_database_has("users", json!({ "id": user.id, "api_token": null }))
        .await;
    app.get("/api/monitors").token(&token).await.assert_unauthorized();

    Ok(())
}
