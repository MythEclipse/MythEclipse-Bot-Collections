use laravel::prelude::*;

use crate::http::handlers::{admin, auth, health, public};

pub fn routes(route: &mut Router) {
    route.get("/health", health::show);
    route.get("/public/bots", public::bots);

    // ── Discord OAuth ────────────────────────────────────────────────────────
    route.get("/auth/discord", auth::discord);
    route.get("/auth/discord/callback", auth::callback);
    route.get("/auth/session", auth::session);
    route.post("/auth/logout", auth::logout);

    route.get("/admin/overview", admin::overview);
    route.get("/admin/roles", admin::roles);
    route.post("/admin/diagnostics", admin::diagnostics);
}
