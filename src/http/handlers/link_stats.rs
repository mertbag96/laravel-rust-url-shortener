use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::models::Link;

#[derive(Serialize)]
pub struct DailyClicks {
    date: String,
    clicks: i64,
}

#[derive(Serialize)]
pub struct ReferrerClicks {
    host: Option<String>,
    clicks: i64,
}

pub async fn show(link: Link) -> laravel::Result<Page> {
    let clicks_count = link.clicks().count().await?;
    let daily = daily_clicks(&link).await?;
    let top_referrers = top_referrers(&link).await?;

    Ok(inertia::render(
        "links/stats",
        props! {
            link => link.item(clicks_count),
            daily,
            top_referrers,
        },
    ))
}

async fn daily_clicks(link: &Link) -> laravel::Result<Vec<DailyClicks>> {
    let start = laravel::time::today().checked_sub(6.days())?;

    let counts: Vec<(String, i64)> = db::table("clicks")
        .select((col("created_at").date().alias("day"), col("*").count().alias("clicks")))
        .filter(col("link_id").eq(link.id) & col("created_at").date().ge(start))
        .group_by([col("created_at").date()])
        .get()
        .await?;

    (0..7)
        .map(|offset| {
            let date = start.checked_add(offset.days())?.to_string();
            let clicks = counts
                .iter()
                .find(|(day, _)| *day == date)
                .map_or(0, |(_, clicks)| *clicks);

            Ok(DailyClicks { date, clicks })
        })
        .collect()
}

async fn top_referrers(link: &Link) -> laravel::Result<Vec<ReferrerClicks>> {
    let rows: Vec<(Option<String>, i64)> = db::table("clicks")
        .select((col("referrer_host").alias("host"), col("*").count().alias("clicks")))
        .filter(col("link_id").eq(link.id))
        .group_by(["referrer_host"])
        .order_by(col("*").count().desc())
        .order_by("referrer_host")
        .limit(5)
        .get()
        .await?;

    Ok(rows
        .into_iter()
        .map(|(host, clicks)| ReferrerClicks { host, clicks })
        .collect())
}
