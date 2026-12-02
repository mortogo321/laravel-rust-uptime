use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("monitors", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("url").length(2048);
            table.integer("interval_seconds").default(60);
            table.integer("timeout_seconds").default(10);
            table.integer("failure_threshold").default(2);
            table.string("escalation_email").nullable();
            table.integer("escalate_after_minutes").default(15);
            table.string("status").length(16).default("pending");
            table.integer("consecutive_failures").default(0);
            table.integer("last_response_ms").nullable();
            table.timestamp("last_checked_at").nullable();
            table.timestamp("next_check_at");
            table.timestamp("paused_at").nullable();
            table.timestamps();

            table.index(["next_check_at", "paused_at"]);
        })
        .await
}
