use laravel::mail::Mailable;
use laravel::prelude::*;

use crate::http::handlers::monitors;
use crate::models::{Incident, Monitor};

#[derive(Mailable)]
#[mail(subject = "[Down] {monitor_name}")]
pub struct MonitorDown {
    pub monitor_name: String,
    pub monitor_url: String,
    pub cause: String,
    pub details_url: String,
}

impl MonitorDown {
    pub fn new(monitor: &Monitor, incident: &Incident) -> laravel::Result<Self> {
        Ok(Self {
            monitor_name: monitor.name.clone(),
            monitor_url: monitor.url.clone(),
            cause: incident.cause.clone(),
            details_url: route!(monitors::show, monitor)?,
        })
    }
}

#[derive(Mailable)]
#[mail(subject = "[Escalated] {monitor_name} is still down")]
pub struct IncidentEscalated {
    pub monitor_name: String,
    pub monitor_url: String,
    pub cause: String,
    pub level: i32,
    pub details_url: String,
}

impl IncidentEscalated {
    pub fn new(monitor: &Monitor, incident: &Incident) -> laravel::Result<Self> {
        Ok(Self {
            monitor_name: monitor.name.clone(),
            monitor_url: monitor.url.clone(),
            cause: incident.cause.clone(),
            level: incident.escalation_level,
            details_url: route!(monitors::show, monitor)?,
        })
    }
}

#[derive(Mailable)]
#[mail(subject = "[Recovered] {monitor_name}")]
pub struct MonitorRecovered {
    pub monitor_name: String,
    pub monitor_url: String,
    pub down_minutes: i64,
    pub details_url: String,
}

impl MonitorRecovered {
    pub fn new(monitor: &Monitor, incident: &Incident) -> laravel::Result<Self> {
        let resolved_at = incident.resolved_at.unwrap_or_else(|| laravel::now().timestamp());

        Ok(Self {
            monitor_name: monitor.name.clone(),
            monitor_url: monitor.url.clone(),
            down_minutes: incident.created_at.diff_in_minutes(&resolved_at),
            details_url: route!(monitors::show, monitor)?,
        })
    }
}
