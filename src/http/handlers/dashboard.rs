use laravel::broadcast::Channel;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::events::MonitorUpdated;
use crate::models::{Incident, Monitor, MonitorStatus, User};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id;
    let channel = Channel::private(format!("users.{user_id}.monitors"))?;
    let updates = || inertia::on_channel::<MonitorUpdated>(channel.clone());

    Ok(inertia::render(
        "Dashboard",
        props! {
            stats => inertia::lazy(async move || Stats::for_user(user_id).await).live(updates()),
            incidents => inertia::lazy(async move || {
                Incident::query()
                    .filter(Incident::unresolved())
                    .has_where(Incident::monitor, Monitor::owned_by(user_id))
                    .with(Incident::monitor)
                    .order_by(Incident::id.desc())
                    .get()
                    .await
            })
            .live(updates()),
        },
    ))
}

#[derive(Serialize)]
struct Stats {
    total: usize,
    up: usize,
    down: usize,
    paused: usize,
}

impl Stats {
    async fn for_user(user_id: i64) -> laravel::Result<Self> {
        let monitors = Monitor::query().filter(Monitor::owned_by(user_id)).get().await?;
        let active_with = |status| {
            monitors
                .iter()
                .filter(|monitor| !monitor.is_paused() && monitor.status == status)
                .count()
        };

        Ok(Self {
            total: monitors.len(),
            up: active_with(MonitorStatus::Up),
            down: active_with(MonitorStatus::Down),
            paused: monitors.iter().filter(|monitor| monitor.is_paused()).count(),
        })
    }
}
