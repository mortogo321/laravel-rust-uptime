mod inspire;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::jobs::CheckMonitor;
use crate::models::Check;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(CheckMonitor::dispatch_due)
        .name("monitors:dispatch-due-checks")
        .every_ten_seconds()
        .on_one_runner()
        .without_overlapping();

    schedule.call(prune_checks).name("checks:prune").daily().on_one_runner();

    schedule
        .command("workflow:recover")
        .every_five_minutes()
        .on_one_runner();
    schedule.command("workflow:prune").daily().on_one_runner();
}

pub async fn prune_checks() -> laravel::Result<()> {
    Check::query()
        .filter(Check::created_at.lt(laravel::now().minus(30.days())))
        .delete()
        .await?;

    Ok(())
}
