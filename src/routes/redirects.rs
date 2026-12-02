use laravel::prelude::*;

use crate::http::handlers::redirects;

pub fn routes(route: &mut Router) {
    route.get("/{slug}", redirects::show);
}
