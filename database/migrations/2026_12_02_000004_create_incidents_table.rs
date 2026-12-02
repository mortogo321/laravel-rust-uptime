use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("incidents", |table| {
            table.id();
            table.foreign_id("monitor_id").constrained().cascade_on_delete();
            table.text("cause");
            table.integer("escalation_level").default(0);
            table.timestamp("acknowledged_at").nullable();
            table.timestamp("resolved_at").nullable();
            table.timestamps();

            table.index(["monitor_id", "resolved_at"]);
        })
        .await
}
