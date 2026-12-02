use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;
use crate::support::ApiTokens;

pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render("Settings/ApiToken", props! { hasToken => user.api_token.is_some() })
}

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    let token = ApiTokens::issue(&mut user).await?;

    inertia::flash("token", token)?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    ApiTokens::revoke(&mut user).await?;

    Ok(Redirect::back().with("status", "API token revoked."))
}
