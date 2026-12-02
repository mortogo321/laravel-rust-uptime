use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::api::{incident_acknowledgements, monitors};
use crate::support::ApiTokens;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));

    route
        .middleware((Authenticate::via::<ApiTokens>(), Throttle::per_minute(60)))
        .group(|route| {
            route.get("/monitors", monitors::index);
            route.get("/monitors/{monitor}", monitors::show);
            route.post(
                "/incidents/{incident}/acknowledgement",
                incident_acknowledgements::store,
            );
        });
}
