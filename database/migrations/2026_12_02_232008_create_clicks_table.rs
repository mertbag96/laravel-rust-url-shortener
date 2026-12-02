use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("clicks", |table| {
            table.id();
            table.foreign_id("link_id").constrained().cascade_on_delete();
            table.string("referrer_host").nullable();
            table.string("user_agent").length(512).nullable();
            table.timestamp("created_at");

            table.index(["link_id", "created_at"]);
        })
        .await
}
