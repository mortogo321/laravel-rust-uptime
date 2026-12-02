use laravel::prelude::*;

use crate::jobs::CheckMonitor;
use crate::models::{Monitor, MonitorPolicy, User};

pub async fn store(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    if monitor.is_paused() {
        return Ok(Redirect::back().with("status", "Resume the monitor before checking it."));
    }

    CheckMonitor { monitor_id: monitor.id }.dispatch().await?;

    Ok(Redirect::back().with("status", "Check queued."))
}
