use laravel::event::Event;

use crate::models::Monitor;

#[derive(Event)]
#[event(broadcast(private = "users.{user_id}.monitors", private = "monitors.{monitor_id}"))]
pub struct MonitorUpdated {
    pub user_id: i64,
    pub monitor_id: i64,
}

impl MonitorUpdated {
    pub fn new(monitor: &Monitor) -> Self {
        Self {
            user_id: monitor.user_id,
            monitor_id: monitor.id,
        }
    }
}

#[derive(Event)]
pub struct IncidentOpened {
    pub incident_id: i64,
}

#[derive(Event)]
pub struct IncidentResolved {
    pub incident_id: i64,
}
