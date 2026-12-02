use laravel::mail::{self, Address};
use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::Queueable;
use laravel::workflow::{Run, Token, workflow};
use serde::{Deserialize, Serialize};

use crate::events::MonitorUpdated;
use crate::mail::{IncidentEscalated, MonitorDown};
use crate::models::{Incident, Monitor, User};

const MAX_ESCALATION_LEVEL: i32 = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum IncidentUpdate {
    Acknowledged { user_id: i64 },
    Resolved,
}

#[derive(Queueable)]
pub struct EscalateIncident {
    pub incident_id: i64,
}

impl EscalateIncident {
    pub fn updates(incident_id: i64) -> Token<IncidentUpdate> {
        Token::new(format!("incidents.{incident_id}.updates"))
    }
}

#[workflow(name = "incidents.escalate")]
impl EscalateIncident {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        let mut updates = run.inbox_for(Self::updates(self.incident_id));

        let Some(escalate_after) = run.step("page the owner", self.page_owner()).await? else {
            return Ok(());
        };

        for level in 1..=MAX_ESCALATION_LEVEL {
            if updates.next().timeout(escalate_after.minutes()).await?.is_some() {
                return Ok(());
            }

            let escalated = run
                .step(format!("escalate to level {level}"), self.escalate(level))
                .await?;

            if !escalated {
                return Ok(());
            }
        }

        Ok(())
    }
}

impl EscalateIncident {
    async fn page_owner(&self) -> laravel::Result<Option<i32>> {
        let Some((incident, monitor)) = self.open_incident().await? else {
            return Ok(None);
        };

        let owner = User::find_or_fail(monitor.user_id).await?;

        mail::to(&owner).send(MonitorDown::new(&monitor, &incident)?).await?;

        Ok(Some(monitor.escalate_after_minutes))
    }

    async fn escalate(&self, level: i32) -> laravel::Result<bool> {
        let Some((mut incident, monitor)) = self.open_incident().await? else {
            return Ok(false);
        };

        update!(incident {
            escalation_level: level
        })
        .await?;

        let recipient = match &monitor.escalation_email {
            Some(email) => Address::new(email),
            None => Address::from(&User::find_or_fail(monitor.user_id).await?),
        };

        mail::to(recipient)
            .send(IncidentEscalated::new(&monitor, &incident)?)
            .await?;

        MonitorUpdated::new(&monitor).dispatch().await?;

        Ok(true)
    }

    async fn open_incident(&self) -> laravel::Result<Option<(Incident, Monitor)>> {
        let Some(incident) = Incident::find(self.incident_id).await? else {
            return Ok(None);
        };

        if incident.is_resolved() || incident.is_acknowledged() {
            return Ok(None);
        }

        let monitor = Monitor::find_or_fail(incident.monitor_id).await?;

        Ok(Some((incident, monitor)))
    }
}
