use laravel::prelude::*;

use crate::http::handlers::pages;

pub fn routes(route: &mut Router) {
    route.get("/", pages::landing);
    route.get("/dashboard", pages::dashboard);
    // Per-bot documents: each Discord application points at its own pair of URLs.
    route.get("/apps/{slug}/privacy", pages::legal_privacy);
    route.get("/apps/{slug}/terms", pages::legal_terms);
    // Support, privacy and terms are one section on the landing page; the old
    // addresses keep working by pointing at it.
    route.redirect("/support", "/#help");
    route.redirect("/privacy", "/#help");
    route.redirect("/terms", "/#help");

    route.fallback(async || laravel::abort(404));
}
