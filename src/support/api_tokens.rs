use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::model::update;
use laravel::prelude::*;
use laravel::str;
use sha2::{Digest, Sha256};

use crate::models::User;

#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        User::first_where(User::api_token.eq(hash(token))).await
    }
}

impl ApiTokens {
    pub async fn issue(user: &mut User) -> laravel::Result<String> {
        let token = str::random(40);

        update!(user {
            api_token: hash(&token)
        })
        .await?;

        Ok(token)
    }

    pub async fn revoke(user: &mut User) -> laravel::Result<()> {
        update!(user {
            api_token: None::<String>
        })
        .await?;

        Ok(())
    }
}

fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token))
}
