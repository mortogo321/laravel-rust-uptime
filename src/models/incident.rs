use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Monitor, User};

#[model]
pub struct Incident {
    pub id: i64,
    pub monitor_id: i64,
    pub cause: String,
    #[default]
    pub escalation_level: i32,
    pub acknowledged_at: Option<Timestamp>,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

impl Incident {
    pub fn unresolved() -> Condition {
        Incident::resolved_at.is_null()
    }

    pub fn is_resolved(&self) -> bool {
        self.resolved_at.is_some()
    }

    pub fn is_acknowledged(&self) -> bool {
        self.acknowledged_at.is_some()
    }
}

#[factory(Incident)]
pub struct IncidentFactory;

impl IncidentFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Incident> {
        create!(Incident {
            monitor: Monitor::factory().down(),
            cause: "HTTP 503",
        })
    }

    pub fn acknowledged(self) -> Self {
        self.state(|incident, _| incident.acknowledged_at(laravel::now()))
    }

    pub fn resolved(self) -> Self {
        self.state(|incident, _| incident.resolved_at(laravel::now()))
    }
}

pub struct IncidentPolicy;

#[policy]
impl IncidentPolicy {
    pub async fn acknowledge(user: &User, incident: &Incident) -> laravel::Result<Access> {
        let monitor = Monitor::find_or_fail(incident.monitor_id).await?;

        if !monitor.is_owned_by(user) {
            return Ok(Access::deny_as_not_found());
        }

        if incident.is_resolved() || incident.is_acknowledged() {
            return Ok(Access::deny("This incident no longer needs acknowledging."));
        }

        Ok(Access::allow())
    }
}
