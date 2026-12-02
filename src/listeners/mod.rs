use laravel::event::{Event, listener};
use laravel::mail;
use laravel::workflow;

use crate::events::{IncidentOpened, IncidentResolved};
use crate::mail::MonitorRecovered;
use crate::models::{Incident, Monitor, User};
use crate::workflows::{EscalateIncident, IncidentUpdate};

#[listener]
pub async fn start_escalation(event: Event<IncidentOpened>) -> laravel::Result<()> {
    EscalateIncident {
        incident_id: event.incident_id,
    }
    .start()
    .unique(format!("incidents.{}.escalation", event.incident_id))
    .claim(EscalateIncident::updates(event.incident_id))
    .await?;

    Ok(())
}

#[listener]
pub async fn stop_escalation(event: Event<IncidentResolved>) -> laravel::Result<()> {
    workflow::resume(EscalateIncident::updates(event.incident_id), IncidentUpdate::Resolved).await?;

    Ok(())
}

#[listener]
pub async fn send_recovery_email(event: Event<IncidentResolved>) -> laravel::Result<()> {
    let incident = Incident::find_or_fail(event.incident_id).await?;
    let monitor = Monitor::find_or_fail(incident.monitor_id).await?;
    let owner = User::find_or_fail(monitor.user_id).await?;

    mail::to(&owner)
        .queue(MonitorRecovered::new(&monitor, &incident)?)
        .await?;

    Ok(())
}
