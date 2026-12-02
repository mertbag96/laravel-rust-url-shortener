use app::models::{Click, Link};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(time: &str) -> Timestamp {
    time.parse().unwrap()
}

fn short_url(slug: &str) -> String {
    format!("{}/{}", laravel::config().app.url, slug)
}

#[laravel::test]
async fn index_lists_links_newest_first_with_click_counts(app: Application) -> laravel::Result<()> {
    let older = create!(Link::factory() { created_at: at("2026-12-01T10:00:00Z") }).await?;
    let newer = create!(Link::factory() { created_at: at("2026-12-02T10:00:00Z") }).await?;
    Click::factory().count(3).for_(Click::link, &newer).create().await?;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("links/index")
        .equals("name", laravel::config().app.name.clone())
        .has_count("links.data", 2)
        .equals("links.data.0.id", newer.id)
        .equals("links.data.0.clicks_count", 3)
        .equals("links.data.0.short_url", short_url(&newer.slug))
        .equals("links.data.1.id", older.id)
        .equals("links.current_page", 1)
        .equals("links.last_page", 1)
        .equals("links.per_page", 10)
        .equals("links.total", 2);

    Ok(())
}

#[laravel::test]
async fn index_paginates_by_10(app: Application) -> laravel::Result<()> {
    Link::factory().count(12).create().await?;

    app.get("/?page=2")
        .await
        .assert_inertia()
        .has_count("links.data", 2)
        .equals("links.current_page", 2)
        .equals("links.last_page", 2)
        .equals("links.total", 12);

    Ok(())
}

#[laravel::test]
async fn a_link_can_be_created_with_a_custom_slug(app: Application) -> laravel::Result<()> {
    app.post("/links")
        .form([("url", "https://laravel.com/docs"), ("slug", "  My-Docs ")])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("links/index")
        .flash("success", "Short link created.");

    app.assert_database_has("links", json!({ "slug": "my-docs", "url": "https://laravel.com/docs" }))
        .await;
    app.assert_database_count("links", 1).await;

    Ok(())
}

#[laravel::test]
async fn a_random_6_character_slug_is_generated_when_none_is_given(app: Application) -> laravel::Result<()> {
    app.post("/links")
        .form([("url", "https://laravel.com"), ("slug", "")])
        .await
        .assert_redirect_to("/");

    let link = Link::query().first_or_fail().await?;

    assert_eq!(link.slug.len(), 6);
    assert!(
        link.slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    );

    Ok(())
}

#[laravel::test]
async fn store_validates_the_url(app: Application) {
    let long_url = format!("https://example.com/{}", "a".repeat(2048));

    for url in ["", "not a url", "ftp://example.com/file", long_url.as_str()] {
        app.post("/links")
            .from("/")
            .form([("url", url)])
            .await
            .assert_redirect_back_with_errors(&["url"]);
    }

    app.assert_database_empty("links").await;
}

#[laravel::test]
async fn store_validates_the_slug(app: Application) -> laravel::Result<()> {
    create!(Link::factory() { slug: "taken" }).await?;
    let too_long = "a".repeat(33);

    for slug in ["ab", too_long.as_str(), "hello_world", "links", "taken", "TAKEN"] {
        app.post("/links")
            .from("/")
            .form([("url", "https://example.com"), ("slug", slug)])
            .await
            .assert_redirect_back_with_errors(&["slug"]);
    }

    app.assert_database_count("links", 1).await;

    Ok(())
}

#[laravel::test]
async fn edit_shows_the_link(app: Application) -> laravel::Result<()> {
    let link = Link::factory().create().await?;

    app.get(format!("/links/{}/edit", link.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("links/edit")
        .equals(
            "link",
            json!({
                "id": link.id,
                "slug": link.slug,
                "url": link.url,
                "short_url": short_url(&link.slug),
            }),
        );

    Ok(())
}

#[laravel::test]
async fn a_link_can_be_updated(app: Application) -> laravel::Result<()> {
    let link = create!(Link::factory() { slug: "old-slug" }).await?;

    app.put(format!("/links/{}", link.id))
        .form([("url", "https://example.com/new"), ("slug", "New-Slug")])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("success", "Short link updated.");

    let link = Link::find_or_fail(link.id).await?;

    assert_eq!(link.slug, "new-slug");
    assert_eq!(link.url, "https://example.com/new");

    Ok(())
}

#[laravel::test]
async fn a_link_can_keep_its_own_slug_when_updated(app: Application) -> laravel::Result<()> {
    let link = create!(Link::factory() { slug: "same" }).await?;

    app.put(format!("/links/{}", link.id))
        .from(&format!("/links/{}/edit", link.id))
        .form([("url", "https://example.com/changed"), ("slug", "same")])
        .await
        .assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn update_requires_a_slug_that_is_not_used_by_another_link(app: Application) -> laravel::Result<()> {
    create!(Link::factory() { slug: "taken" }).await?;
    let link = Link::factory().create().await?;
    let edit = format!("/links/{}/edit", link.id);

    for slug in ["", "taken"] {
        app.put(format!("/links/{}", link.id))
            .from(&edit)
            .form([("url", "https://example.com"), ("slug", slug)])
            .await
            .assert_redirect_back_with_errors(&["slug"]);
    }

    Ok(())
}

#[laravel::test]
async fn a_link_and_its_clicks_can_be_deleted(app: Application) -> laravel::Result<()> {
    let link = Link::factory().create().await?;
    Click::factory().count(2).for_(Click::link, &link).create().await?;

    app.delete(format!("/links/{}", link.id))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("success", "Short link deleted.");

    app.assert_database_empty("links").await;
    app.assert_database_empty("clicks").await;

    Ok(())
}

#[laravel::test]
async fn stats_shows_zero_filled_daily_clicks_and_top_referrers(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-03T12:00:00Z"));

    let link = Link::factory().create().await?;
    create!(Click::factory() { link: &link, created_at: at("2026-12-03T09:00:00Z"), referrer_host: Some("google.com") })
        .await?;
    create!(Click::factory() { link: &link, created_at: at("2026-12-03T10:00:00Z"), referrer_host: Some("google.com") })
        .await?;
    create!(Click::factory() { link: &link, created_at: at("2026-12-03T11:00:00Z"), referrer_host: Some("google.com") })
        .await?;
    create!(Click::factory() { link: &link, created_at: at("2026-11-28T23:59:59Z"), referrer_host: None::<String> })
        .await?;
    create!(Click::factory() { link: &link, created_at: at("2026-11-28T00:00:00Z"), referrer_host: None::<String> })
        .await?;
    create!(Click::factory() { link: &link, created_at: at("2026-11-20T10:00:00Z"), referrer_host: Some("x.com") })
        .await?;

    app.get(format!("/links/{}/stats", link.id))
        .await
        .assert_ok()
        .assert_inertia()
        .component("links/stats")
        .equals("link.id", link.id)
        .equals("link.clicks_count", 6)
        .equals(
            "daily",
            json!([
                { "date": "2026-11-27", "clicks": 0 },
                { "date": "2026-11-28", "clicks": 2 },
                { "date": "2026-11-29", "clicks": 0 },
                { "date": "2026-11-30", "clicks": 0 },
                { "date": "2026-12-01", "clicks": 0 },
                { "date": "2026-12-02", "clicks": 0 },
                { "date": "2026-12-03", "clicks": 3 },
            ]),
        )
        .equals(
            "top_referrers",
            json!([
                { "host": "google.com", "clicks": 3 },
                { "host": null, "clicks": 2 },
                { "host": "x.com", "clicks": 1 },
            ]),
        );

    Ok(())
}

#[laravel::test]
async fn unknown_links_return_404(app: Application) {
    app.get("/links/999/edit").await.assert_not_found();
    app.get("/links/999/stats").await.assert_not_found();
    app.put("/links/999")
        .form([("url", "https://example.com"), ("slug", "abc")])
        .await
        .assert_not_found();
    app.delete("/links/999").await.assert_not_found();
}
