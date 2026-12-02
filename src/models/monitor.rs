use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, HasMany, HasOne, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Check, Incident, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MonitorStatus {
    Pending,
    Up,
    Down,
}

#[model]
pub struct Monitor {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub url: String,
    #[default]
    pub interval_seconds: i32,
    #[default]
    pub timeout_seconds: i32,
    #[default]
    pub failure_threshold: i32,
    pub escalation_email: Option<String>,
    #[default]
    pub escalate_after_minutes: i32,
    #[default]
    pub status: MonitorStatus,
    #[default]
    pub consecutive_failures: i32,
    pub last_response_ms: Option<i32>,
    pub last_checked_at: Option<Timestamp>,
    pub next_check_at: Timestamp,
    pub paused_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub checks: HasMany<Check>,
    #[has_many]
    pub incidents: HasMany<Incident>,
    #[has_one(latest_of_many, filter = Incident::unresolved())]
    pub open_incident: HasOne<Option<Incident>>,
}

impl Monitor {
    pub fn owned_by(user_id: i64) -> Condition {
        Monitor::user_id.eq(user_id)
    }

    pub fn due() -> Condition {
        Monitor::paused_at.is_null() & Monitor::next_check_at.le(laravel::now())
    }

    pub fn is_owned_by(&self, user: &User) -> bool {
        self.user_id == user.id
    }

    pub fn is_paused(&self) -> bool {
        self.paused_at.is_some()
    }
}

#[factory(Monitor)]
pub struct MonitorFactory;

impl MonitorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Monitor> {
        create!(Monitor {
            user: User::factory(),
            name: fake.company(),
            url: fake.url(),
            next_check_at: laravel::now(),
        })
    }

    pub fn up(self) -> Self {
        self.state(|monitor, _| monitor.status(MonitorStatus::Up))
    }

    pub fn down(self) -> Self {
        self.state(|monitor, _| monitor.status(MonitorStatus::Down).consecutive_failures(2))
    }

    pub fn paused(self) -> Self {
        self.state(|monitor, _| monitor.paused_at(laravel::now()))
    }
}

pub struct MonitorPolicy;

#[policy]
impl MonitorPolicy {
    pub fn manage(user: &User, monitor: &Monitor) -> Access {
        if monitor.is_owned_by(user) {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
