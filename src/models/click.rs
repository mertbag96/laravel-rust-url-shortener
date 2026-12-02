use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::Link;

#[model]
pub struct Click {
    pub id: i64,
    pub link_id: i64,
    pub referrer_host: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,

    #[belongs_to]
    pub link: BelongsTo<Link>,
}

#[factory(Click)]
pub struct ClickFactory;

impl ClickFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Click> {
        let referrers = [
            "google.com",
            "x.com",
            "news.ycombinator.com",
            "reddit.com",
            "github.com",
        ];

        create!(Click {
            link: Link::factory(),
            referrer_host: fake.boolean(70).then(|| fake.pick(&referrers).to_string()),
            user_agent: Some("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)".to_string()),
            created_at: fake.past(6.days()),
        })
    }
}
