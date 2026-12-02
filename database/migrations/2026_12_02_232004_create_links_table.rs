use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("links", |table| {
            table.id();
            table.string("slug").length(32).unique();
            table.string("url").length(2048);
            table.timestamps();
        })
        .await
}
