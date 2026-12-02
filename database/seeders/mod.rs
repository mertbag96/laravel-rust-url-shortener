use laravel::db::seeder;

use crate::models::{Click, Link};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let links = Link::factory().count(15).create().await?;

    for link in &links {
        let clicks = (link.id as usize * 17) % 41;

        Click::factory().count(clicks).for_(Click::link, link).create().await?;
    }

    Ok(())
}
