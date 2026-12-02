use laravel::prelude::*;

use crate::http::handlers::{link_stats, links};

pub fn routes(route: &mut Router) {
    route.get("/", links::index);
    route.post("/links", links::store);
    route.get("/links/{link}/edit", links::edit);
    route.put("/links/{link}", links::update);
    route.delete("/links/{link}", links::destroy);
    route.get("/links/{link}/stats", link_stats::show);

    route.fallback(async || laravel::abort(404));
}
