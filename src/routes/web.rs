use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::auth::{password_reset_links, password_resets, registrations, sessions};
use crate::http::handlers::{
    api_tokens, dashboard, incident_acknowledgements, monitor_checks, monitor_pauses, monitors, welcome,
};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);

        route.get("/login", sessions::create);
        route.post("/login", sessions::store);

        route.get("/forgot-password", password_reset_links::create);
        route.post("/forgot-password", password_reset_links::store);

        route.get("/reset-password/{token}", password_resets::create);
        route.post("/reset-password", password_resets::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);

        resource!(monitors);
        route.post("/monitors/{monitor}/pause", monitor_pauses::store);
        route.delete("/monitors/{monitor}/pause", monitor_pauses::destroy);
        route
            .post("/monitors/{monitor}/checks", monitor_checks::store)
            .middleware(Throttle::per_minute(6).bucket("monitor-checks"));

        route.post(
            "/incidents/{incident}/acknowledgement",
            incident_acknowledgements::store,
        );

        route.get("/settings/api-token", api_tokens::show);
        route.post("/settings/api-token", api_tokens::store);
        route.delete("/settings/api-token", api_tokens::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
