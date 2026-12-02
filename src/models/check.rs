use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Monitor;

#[model]
pub struct Check {
    pub id: i64,
    pub monitor_id: i64,
    pub is_up: bool,
    pub status_code: Option<i32>,
    pub response_ms: Option<i32>,
    pub error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub monitor: BelongsTo<Monitor>,
}

#[factory(Check)]
pub struct CheckFactory;

impl CheckFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Check> {
        create!(Check {
            monitor: Monitor::factory(),
            is_up: true,
            status_code: 200,
            response_ms: fake.number(40..=400),
        })
    }

    pub fn failed(self) -> Self {
        self.state(|check, _| check.is_up(false).status_code(503).error("HTTP 503"))
    }
}
