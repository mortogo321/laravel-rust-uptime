use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::events::MonitorUpdated;
use crate::models::{Monitor, MonitorPolicy, User};

pub async fn store(user: Authenticated<User>, mut monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    update!(monitor {
        paused_at: laravel::now()
    })
    .await?;

    MonitorUpdated::new(&monitor).dispatch().await?;

    Ok(Redirect::back().with("status", "Monitor paused."))
}

pub async fn destroy(user: Authenticated<User>, mut monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    update!(monitor {
        paused_at: None::<Timestamp>,
        next_check_at: laravel::now(),
    })
    .await?;

    MonitorUpdated::new(&monitor).dispatch().await?;

    Ok(Redirect::back().with("status", "Monitor resumed."))
}
