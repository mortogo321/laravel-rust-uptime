use laravel::model::update;
use laravel::prelude::*;
use laravel::workflow;

use crate::events::MonitorUpdated;
use crate::models::{Incident, IncidentPolicy, Monitor, User};
use crate::workflows::{EscalateIncident, IncidentUpdate};

pub async fn acknowledge(user: &User, mut incident: Incident) -> laravel::Result<Incident> {
    user.authorize(IncidentPolicy::acknowledge, &incident).await?;

    update!(incident {
        acknowledged_at: laravel::now()
    })
    .await?;

    workflow::resume(
        EscalateIncident::updates(incident.id),
        IncidentUpdate::Acknowledged { user_id: user.id },
    )
    .await?;

    let monitor = Monitor::find_or_fail(incident.monitor_id).await?;

    MonitorUpdated::new(&monitor).dispatch().await?;

    Ok(incident)
}
