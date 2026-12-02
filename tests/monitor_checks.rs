use app::http::handlers::monitors;
use app::jobs::CheckMonitor;
use app::models::{Monitor, User};
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_queue_a_check(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().for_(Monitor::user, &user).create().await?;

    app.post(format!("/monitors/{}/checks", monitor.id))
        .acting_as(&user)
        .from(&route!(monitors::show, &monitor)?)
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Check queued.");

    queue.assert_pushed_where::<CheckMonitor>(|job| job.monitor_id == monitor.id);

    Ok(())
}

#[laravel::test]
async fn paused_monitors_are_not_checked(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().paused().for_(Monitor::user, &user).create().await?;

    app.post(format!("/monitors/{}/checks", monitor.id))
        .acting_as(&user)
        .from(&route!(monitors::show, &monitor)?)
        .await
        .assert_redirect_back()
        .assert_session_has("status", "Resume the monitor before checking it.");

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn users_cannot_check_other_users_monitors(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().create().await?;

    app.post(format!("/monitors/{}/checks", monitor.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn manual_checks_are_throttled(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let monitor = Monitor::factory().for_(Monitor::user, &user).create().await?;
    let url = format!("/monitors/{}/checks", monitor.id);

    for _ in 0..6 {
        app.post(&url).acting_as(&user).await.assert_redirect();
    }

    app.post(&url).acting_as(&user).await.assert_too_many_requests();

    queue.assert_pushed_times::<CheckMonitor>(6);

    Ok(())
}
