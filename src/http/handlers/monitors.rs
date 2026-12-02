use laravel::broadcast::Channel;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::events::MonitorUpdated;
use crate::models::{Check, Incident, Monitor, MonitorPolicy, User};

const RECENT_CHECKS: u64 = 60;
const RECENT_INCIDENTS: u64 = 10;

#[laravel::input(fills = Monitor)]
#[validate(authenticated)]
pub struct MonitorForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, url, max_length(2048))]
    pub url: String,
    #[validate(required, min_value(30), max_value(86400))]
    pub interval_seconds: i32,
    #[validate(required, min_value(1), max_value(30))]
    pub timeout_seconds: i32,
    #[validate(required, min_value(1), max_value(10))]
    pub failure_threshold: i32,
    #[validate(email, max_length(255))]
    pub escalation_email: Option<String>,
    #[validate(required, min_value(1), max_value(1440))]
    pub escalate_after_minutes: i32,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id;

    Ok(inertia::render(
        "Monitors/Index",
        props! {
            monitors => inertia::lazy(async move || {
                Monitor::query()
                    .filter(Monitor::owned_by(user_id))
                    .with(Monitor::open_incident)
                    .order_by(Monitor::name)
                    .order_by(Monitor::id)
                    .get()
                    .await
            })
            .live(inertia::on_channel::<MonitorUpdated>(Channel::private(format!("users.{user_id}.monitors"))?)),
        },
    ))
}

pub async fn create() -> Page {
    inertia::render("Monitors/Create", ())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<MonitorForm>,
) -> laravel::Result<Redirect> {
    let monitor = create!(Monitor {
        user: &user,
        next_check_at: laravel::now(),
        ..input
    })
    .await?;

    Ok(redirect!(show, &monitor).with("status", "Monitor created. The first check runs shortly."))
}

pub async fn show(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    let monitor_id = monitor.id;
    let channel = Channel::private(format!("monitors.{monitor_id}"))?;
    let updates = || inertia::on_channel::<MonitorUpdated>(channel.clone());

    Ok(inertia::render(
        "Monitors/Show",
        props! {
            monitor => inertia::lazy(async move || {
                Monitor::query().with(Monitor::open_incident).find_or_fail(monitor_id).await
            })
            .live(updates()),
            checks => inertia::lazy(async move || {
                Check::query()
                    .filter(Check::monitor_id.eq(monitor_id))
                    .order_by(Check::id.desc())
                    .limit(RECENT_CHECKS)
                    .get()
                    .await
            })
            .live(updates()),
            incidents => inertia::lazy(async move || {
                Incident::query()
                    .filter(Incident::monitor_id.eq(monitor_id))
                    .order_by(Incident::id.desc())
                    .limit(RECENT_INCIDENTS)
                    .get()
                    .await
            })
            .live(updates()),
        },
    ))
}

pub async fn edit(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    Ok(inertia::render("Monitors/Edit", props! { monitor }))
}

pub async fn update(user: Authenticated<User>, mut monitor: Monitor, request: Request) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    let input: MonitorForm = request.validate().await?;

    update!(monitor { ..input }).await?;

    MonitorUpdated::new(&monitor).dispatch().await?;

    Ok(redirect!(show, &monitor).with("status", "Monitor updated."))
}

pub async fn destroy(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    monitor.delete().await?;

    Ok(redirect!(index).with("status", "Monitor deleted."))
}
