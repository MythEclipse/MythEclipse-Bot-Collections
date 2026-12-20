//! The route catalogue: the one place that names every route this application
//! mounts, what surface it belongs to and what it is for.
//!
//! `tests/routes.rs` runs the router's own listing (`route:list --json`) and
//! compares it with [`routes`], so a route added to `web.rs` / `api.rs` without a
//! catalogue entry — or an entry left behind after a route was removed — fails
//! the build. Framework-mounted routes are listed too, with [`Surface::Framework`],
//! so the comparison is exact rather than "everything except a known list".

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    /// JSON API under `/api/*`.
    Api,
    /// Inertia pages, redirects and the not-found fallback.
    Web,
    /// Mounted by the framework (workflow resume, API fallback, page fallback).
    Framework,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteEntry {
    /// `GET`, `POST`, `GET,POST` or `ANY` (a redirect answers every method).
    pub method: &'static str,
    pub path: &'static str,
    pub surface: Surface,
    /// The handler `route:list` reports for this route.
    pub handler: &'static str,
    pub notes: &'static str,
}

pub const ROUTES: &[RouteEntry] = &[
    // ── Pages (Inertia) ─────────────────────────────────────────────────────
    RouteEntry {
        method: "GET",
        path: "/",
        surface: Surface::Web,
        handler: "app::http::handlers::pages::landing",
        notes: "Landing: hero, product cards from /api/public/bots, #help section (support, privacy, terms)",
    },
    RouteEntry {
        method: "GET",
        path: "/dashboard",
        surface: Surface::Web,
        handler: "app::http::handlers::pages::dashboard",
        notes: "Dashboard: sign-in state, overview, role-safety review, diagnostics playground",
    },
    RouteEntry {
        method: "GET",
        path: "/apps/{slug}/privacy",
        surface: Surface::Web,
        handler: "app::http::handlers::pages::legal_privacy",
        notes: "Per-bot privacy document (booster-role, gmw; unknown slug renders the not-found document)",
    },
    RouteEntry {
        method: "GET",
        path: "/apps/{slug}/terms",
        surface: Surface::Web,
        handler: "app::http::handlers::pages::legal_terms",
        notes: "Per-bot terms document (booster-role, gmw; unknown slug renders the not-found document)",
    },
    RouteEntry {
        method: "ANY",
        path: "/support",
        surface: Surface::Web,
        handler: "redirect 302 Found → /#help",
        notes: "Legacy address; redirects to the landing help section",
    },
    RouteEntry {
        method: "ANY",
        path: "/privacy",
        surface: Surface::Web,
        handler: "redirect 302 Found → /#help",
        notes: "Legacy address; redirects to the landing help section",
    },
    RouteEntry {
        method: "ANY",
        path: "/terms",
        surface: Surface::Web,
        handler: "redirect 302 Found → /#help",
        notes: "Legacy address; redirects to the landing help section",
    },
    // ── API ─────────────────────────────────────────────────────────────────
    RouteEntry {
        method: "GET",
        path: "/api/health",
        surface: Surface::Api,
        handler: "app::http::handlers::health::show",
        notes: "{\"ok\":true,\"service\":\"booster-role-api\"}",
    },
    RouteEntry {
        method: "GET",
        path: "/api/public/bots",
        surface: Surface::Api,
        handler: "app::http::handlers::public::bots",
        notes: "Bot catalogue (booster-role, gmw)",
    },
    RouteEntry {
        method: "GET",
        path: "/api/auth/discord",
        surface: Surface::Api,
        handler: "app::http::handlers::auth::discord",
        notes: "302 to Discord authorize + dcbot_oauth_state cookie (600 s) + no-store",
    },
    RouteEntry {
        method: "GET",
        path: "/api/auth/discord/callback",
        surface: Surface::Api,
        handler: "app::http::handlers::auth::callback",
        notes: "Exchanges the code, checks the guild permission, sets dcbot_session; 302 /dashboard (or ?auth=state|denied|error)",
    },
    RouteEntry {
        method: "GET",
        path: "/api/auth/session",
        surface: Surface::Api,
        handler: "app::http::handlers::auth::session",
        notes: "200 {user, expiresAt} / 401 {\"error\":\"Not signed in\"}",
    },
    RouteEntry {
        method: "POST",
        path: "/api/auth/logout",
        surface: Surface::Api,
        handler: "app::http::handlers::auth::logout",
        notes: "204, clears the session cookie",
    },
    RouteEntry {
        method: "GET",
        path: "/api/admin/overview",
        surface: Surface::Api,
        handler: "app::http::handlers::admin::overview",
        notes: "200 {overview, user} / 401 / 502 / 503",
    },
    RouteEntry {
        method: "GET",
        path: "/api/admin/roles",
        surface: Surface::Api,
        handler: "app::http::handlers::admin::roles",
        notes: "200 {reviews, user} / 401 / 502 / 503",
    },
    RouteEntry {
        method: "POST",
        path: "/api/admin/diagnostics",
        surface: Surface::Api,
        handler: "app::http::handlers::admin::diagnostics",
        notes: "Additive: judges a submitted role with domain::verification::verify_booster_role; 200 / 401 / 422",
    },
    // ── Framework-mounted ───────────────────────────────────────────────────
    RouteEntry {
        method: "GET,POST",
        path: "/_workflow/resume",
        surface: Surface::Framework,
        handler: "laravel::workflow::url::accept",
        notes: "Durable workflow resume endpoint; unused by this app",
    },
    RouteEntry {
        method: "GET",
        path: "/api/{fallback}",
        surface: Surface::Framework,
        handler: "laravel::routing::table::not_found",
        notes: "Unknown /api/* → 404 {\"message\":\"Not Found\"}",
    },
    RouteEntry {
        method: "GET",
        path: "/{fallback}",
        surface: Surface::Framework,
        handler: "app::routes::web::routes::{{closure}}",
        notes: "Unknown page → 404 (renders the Inertia Error page for HTML requests)",
    },
];

pub fn routes() -> &'static [RouteEntry] {
    ROUTES
}
