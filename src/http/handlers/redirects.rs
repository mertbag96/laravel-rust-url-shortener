use laravel::http::File;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Click, Link};

pub async fn show(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    if !is_slug(&slug) {
        return public_file(&slug);
    }

    let link = Link::query().filter(Link::slug.eq(&slug)).first_or_fail().await?;

    create!(Click {
        link_id: link.id,
        referrer_host: referrer_host(request.header("referer")),
        user_agent: user_agent(request.header("user-agent")),
        created_at: laravel::now().timestamp(),
    })
    .await?;

    Ok(Redirect::to(link.url).into_response())
}

// Matched routes win over public/, so top-level files such as favicon.ico land here...
fn public_file(name: &str) -> laravel::Result<Response> {
    let is_safe_name = !name.starts_with('.')
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'));

    if !is_safe_name {
        return Err(laravel::abort(404));
    }

    Ok(File::new(format!("public/{name}")).into_response())
}

fn is_slug(slug: &str) -> bool {
    (3..=32).contains(&slug.len())
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn referrer_host(referrer: Option<&str>) -> Option<String> {
    let url = url::Url::parse(referrer?).ok()?;

    url.host_str().filter(|host| !host.is_empty()).map(str::to_lowercase)
}

fn user_agent(user_agent: Option<&str>) -> Option<String> {
    user_agent
        .filter(|agent| !agent.is_empty())
        .map(|agent| agent.chars().take(512).collect())
}
