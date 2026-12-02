use app::models::{Click, Link};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_short_link_redirects_and_records_a_click(app: Application) -> laravel::Result<()> {
    let link = create!(Link::factory() { slug: "docs", url: "https://laravel.com/docs" }).await?;

    app.get("/docs")
        .header("referer", "https://News.YCombinator.com/item?id=1")
        .header("user-agent", "TestAgent/1.0")
        .await
        .assert_found()
        .assert_redirect_to("https://laravel.com/docs");

    let click = Click::query().first_or_fail().await?;

    assert_eq!(click.link_id, link.id);
    assert_eq!(click.referrer_host.as_deref(), Some("news.ycombinator.com"));
    assert_eq!(click.user_agent.as_deref(), Some("TestAgent/1.0"));
    app.assert_database_count("clicks", 1).await;

    Ok(())
}

#[laravel::test]
async fn missing_or_invalid_referrers_are_stored_as_null(app: Application) -> laravel::Result<()> {
    create!(Link::factory() { slug: "docs" }).await?;

    app.get("/docs").await.assert_found();
    app.get("/docs").header("referer", "").await.assert_found();
    app.get("/docs").header("referer", "not-a-url").await.assert_found();

    app.assert_database_count("clicks", 3).await;
    app.assert_database_missing("clicks", json!({ "referrer_host": "not-a-url" }))
        .await;
    assert!(Click::all().await?.iter().all(|click| click.referrer_host.is_none()));

    Ok(())
}

#[laravel::test]
async fn long_user_agents_are_truncated_to_512_characters(app: Application) -> laravel::Result<()> {
    create!(Link::factory() { slug: "docs" }).await?;

    app.get("/docs")
        .header("user-agent", "a".repeat(600))
        .await
        .assert_found();

    let click = Click::query().first_or_fail().await?;

    assert_eq!(click.user_agent.map(|agent| agent.len()), Some(512));

    Ok(())
}

#[laravel::test]
async fn the_redirect_does_not_start_a_session_or_set_cookies(app: Application) -> laravel::Result<()> {
    create!(Link::factory() { slug: "docs" }).await?;

    app.get("/docs")
        .await
        .assert_found()
        .assert_header_missing("set-cookie");

    Ok(())
}

#[laravel::test]
async fn unknown_or_invalid_slugs_return_404_and_record_nothing(app: Application) {
    app.get("/nope").await.assert_not_found();
    app.get("/ab").await.assert_not_found();
    app.get("/Has_Caps").await.assert_not_found();

    app.assert_database_empty("clicks").await;
}

#[laravel::test]
async fn top_level_public_files_are_still_served(app: Application) {
    app.get("/favicon.ico").await.assert_ok();
    app.get("/missing.txt").await.assert_not_found();
    app.get("/..%2F.env").await.assert_not_found();
}
