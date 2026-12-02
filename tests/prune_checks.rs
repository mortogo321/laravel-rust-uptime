use app::console::prune_checks;
use app::models::{Check, Monitor};
use laravel::testing::prelude::*;

#[laravel::test]
async fn checks_older_than_thirty_days_are_pruned(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let old = Check::factory().for_(Check::monitor, &monitor).create().await?;

    app.travel(31.days());
    let recent = Check::factory().for_(Check::monitor, &monitor).create().await?;

    prune_checks().await?;

    app.assert_model_missing(&old).await;
    app.assert_model_exists(&recent).await;

    Ok(())
}
