use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Link, LinkItem};

#[derive(Serialize)]
pub struct PaginatedLinks {
    data: Vec<LinkItem>,
    current_page: u64,
    last_page: u64,
    per_page: u64,
    total: u64,
}

#[derive(Serialize)]
pub struct EditableLink {
    id: i64,
    slug: String,
    url: String,
    short_url: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct StoreLink {
    #[validate(required, max_length(2048), url)]
    pub url: String,
    #[transform(lowercase)]
    #[validate(
        min_length(3),
        max_length(32),
        regex(r"\A[a-z0-9-]+\z").message("The slug may only contain lowercase letters, numbers and dashes."),
        not_one_of("links", "up", "build", "storage").message("This slug is reserved."),
        unique(Link::slug).message("This slug is already taken.")
    )]
    pub slug: Option<String>,
}

#[laravel::input(fills = Link)]
#[validate(anyone)]
pub struct UpdateLink {
    #[validate(required, max_length(2048), url)]
    pub url: String,
    #[transform(lowercase)]
    #[validate(
        required,
        min_length(3),
        max_length(32),
        regex(r"\A[a-z0-9-]+\z").message("The slug may only contain lowercase letters, numbers and dashes."),
        not_one_of("links", "up", "build", "storage").message("This slug is reserved."),
        unique(Link::slug, ignore = route("link")).message("This slug is already taken.")
    )]
    pub slug: String,
}

pub async fn index() -> laravel::Result<Page> {
    let links = Link::query()
        .with_count(Link::clicks)
        .latest(Link::created_at)
        .order_by(Link::id.desc())
        .paginate(10)
        .await?;

    let links = PaginatedLinks {
        data: links
            .items()
            .iter()
            .map(|link| link.item(link.clicks.count()))
            .collect(),
        current_page: links.current_page(),
        last_page: links.last_page(),
        per_page: links.per_page(),
        total: links.total(),
    };

    Ok(inertia::render("links/index", props! { links }))
}

pub async fn store(Valid(input): Valid<StoreLink>) -> laravel::Result<Redirect> {
    let slug = match input.slug {
        Some(slug) => slug,
        None => Link::generate_unique_slug().await?,
    };

    create!(Link { slug, url: input.url }).await?;

    inertia::flash("success", "Short link created.")?;

    Ok(redirect!(index))
}

pub async fn edit(link: Link) -> Page {
    let link = EditableLink {
        id: link.id,
        short_url: link.short_url(),
        slug: link.slug,
        url: link.url,
    };

    inertia::render("links/edit", props! { link })
}

pub async fn update(mut link: Link, Valid(input): Valid<UpdateLink>) -> laravel::Result<Redirect> {
    update!(link { ..input }).await?;

    inertia::flash("success", "Short link updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(link: Link) -> laravel::Result<Redirect> {
    link.delete().await?;

    inertia::flash("success", "Short link deleted.")?;

    Ok(redirect!(index))
}
