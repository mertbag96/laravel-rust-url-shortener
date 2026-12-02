use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Click;

pub const RESERVED_SLUGS: [&str; 4] = ["links", "up", "build", "storage"];

#[model]
pub struct Link {
    pub id: i64,
    pub slug: String,
    pub url: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub clicks: HasMany<Click>,
}

impl Link {
    pub async fn generate_unique_slug() -> laravel::Result<String> {
        loop {
            let slug = laravel::str::random(6).to_lowercase();

            if !RESERVED_SLUGS.contains(&slug.as_str()) && !Link::query().filter(Link::slug.eq(&slug)).exists().await? {
                return Ok(slug);
            }
        }
    }

    pub fn short_url(&self) -> String {
        format!("{}/{}", laravel::config().app.url.trim_end_matches('/'), self.slug)
    }

    pub fn item(&self, clicks_count: u64) -> LinkItem {
        LinkItem {
            id: self.id,
            slug: self.slug.clone(),
            url: self.url.clone(),
            short_url: self.short_url(),
            clicks_count,
            created_at: self.created_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct LinkItem {
    pub id: i64,
    pub slug: String,
    pub url: String,
    pub short_url: String,
    pub clicks_count: u64,
    pub created_at: Timestamp,
}

#[factory(Link)]
pub struct LinkFactory;

impl LinkFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Link> {
        create!(Link {
            slug: fake.unique().alphanumeric(6).to_lowercase(),
            url: fake.url(),
        })
    }
}
