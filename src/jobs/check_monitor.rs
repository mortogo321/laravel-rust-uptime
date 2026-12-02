use std::time::Instant;

use laravel::db;
use laravel::http::client::{self, Error};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::events::{IncidentOpened, IncidentResolved, MonitorUpdated};
use crate::models::{Check, Incident, Monitor, MonitorStatus};

const DUE_BATCH_SIZE: u64 = 500;

#[derive(Queueable)]
pub struct CheckMonitor {
    pub monitor_id: i64,
}

#[job]
impl CheckMonitor {
    async fn handle(self) -> laravel::Result<()> {
        let Some(monitor) = Monitor::find(self.monitor_id).await? else {
            return Ok(());
        };

        if monitor.is_paused() {
            return Ok(());
        }

        let probe = Probe::run(&monitor).await;

        db::transaction(async |_| record(monitor.id, &probe).await).await
    }
}

impl CheckMonitor {
    pub async fn dispatch_due() -> laravel::Result<()> {
        let monitors = Monitor::query()
            .filter(Monitor::due())
            .oldest(Monitor::next_check_at)
            .limit(DUE_BATCH_SIZE)
            .get()
            .await?;

        for mut monitor in monitors {
            update!(monitor {
                next_check_at: laravel::now().plus(monitor.interval_seconds.seconds()),
            })
            .await?;

            CheckMonitor { monitor_id: monitor.id }.dispatch().await?;
        }

        Ok(())
    }
}

struct Probe {
    is_up: bool,
    status_code: Option<i32>,
    response_ms: i32,
    error: Option<String>,
}

impl Probe {
    async fn run(monitor: &Monitor) -> Self {
        let started = Instant::now();
        let result = client::get(monitor.url.as_str())
            .timeout(monitor.timeout_seconds.seconds())
            .await;
        let response_ms = i32::try_from(started.elapsed().as_millis()).unwrap_or(i32::MAX);

        match result {
            Ok(response) => {
                let status = response.status().as_u16();

                Self {
                    is_up: !response.failed(),
                    status_code: Some(i32::from(status)),
                    response_ms,
                    error: response.failed().then(|| format!("HTTP {status}")),
                }
            }
            Err(Error::Connection(error)) if error.is_timeout() => Self::failed(
                response_ms,
                format!("Timed out after {} seconds", monitor.timeout_seconds),
            ),
            Err(error) => Self::failed(response_ms, error.to_string()),
        }
    }

    fn failed(response_ms: i32, error: String) -> Self {
        Self {
            is_up: false,
            status_code: None,
            response_ms,
            error: Some(error),
        }
    }
}

async fn record(monitor_id: i64, probe: &Probe) -> laravel::Result<()> {
    let mut monitor = Monitor::query().lock_for_update().find_or_fail(monitor_id).await?;

    create!(Check {
        monitor: &monitor,
        is_up: probe.is_up,
        status_code: probe.status_code,
        response_ms: probe.response_ms,
        error: probe.error.clone(),
    })
    .await?;

    let failures = if probe.is_up {
        0
    } else {
        monitor.consecutive_failures + 1
    };
    let status = if probe.is_up {
        MonitorStatus::Up
    } else if failures >= monitor.failure_threshold {
        MonitorStatus::Down
    } else {
        monitor.status
    };

    update!(monitor {
        status: status,
        consecutive_failures: failures,
        last_response_ms: probe.response_ms,
        last_checked_at: laravel::now(),
    })
    .await?;

    let open_incident = monitor.incidents().filter(Incident::unresolved()).first().await?;

    match (status, open_incident) {
        (MonitorStatus::Up, Some(mut incident)) => {
            update!(incident {
                resolved_at: laravel::now()
            })
            .await?;

            IncidentResolved {
                incident_id: incident.id,
            }
            .dispatch()
            .await?;
        }
        (MonitorStatus::Down, None) => {
            let incident = create!(Incident {
                monitor: &monitor,
                cause: probe.error.clone().unwrap_or_default(),
            })
            .await?;

            IncidentOpened {
                incident_id: incident.id,
            }
            .dispatch()
            .await?;
        }
        _ => {}
    }

    MonitorUpdated::new(&monitor).dispatch().await?;

    Ok(())
}
