use laravel::pagination::Paginator;
use laravel::prelude::*;

use crate::models::{Monitor, MonitorPolicy, User};

const PER_PAGE: u64 = 50;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Paginator<Monitor>>> {
    let monitors = Monitor::query()
        .filter(Monitor::owned_by(user.id))
        .with(Monitor::open_incident)
        .order_by(Monitor::id)
        .paginate(PER_PAGE)
        .await?;

    Ok(Json(monitors))
}

pub async fn show(user: Authenticated<User>, mut monitor: Monitor) -> laravel::Result<Json<Monitor>> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    monitor.load(Monitor::open_incident).await?;

    Ok(Json(monitor))
}
