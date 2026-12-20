use laravel::cookie::EncryptCookies;
use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::PreventRequestForgery;
use laravel::session::StartSession;
use laravel::{Application, inertia};

use crate::http::middleware::HandleInertiaRequests;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
        .with_middleware(|middleware, config| {
            let mut hosts = vec![
                "dcbot.asepharyana.my.id".to_owned(),
                "127.0.0.1".to_owned(),
                "localhost".to_owned(),
            ];

            if let Ok(url) = url::Url::parse(&config.app.url)
                && let Some(host) = url.host_str()
            {
                let host = host.to_owned();
                if !hosts.contains(&host) {
                    hosts.push(host);
                }
            }

            middleware
                .trust_proxies(["127.0.0.1", "::1"])
                .trust_hosts(hosts)
                .web(|web| {
                    // The dashboard authenticates with its own stateless HMAC cookie
                    // (dcbot_session, set on /api/auth/*), and every web route is a GET.
                    // The framework's session, cookie encryption and CSRF token would
                    // only add a required APP_KEY and a sessions table for nothing, so
                    // the web group runs without them; the api group never had them.
                    web.remove::<EncryptCookies>()
                        .remove::<StartSession>()
                        .remove::<PreventRequestForgery>()
                        .append(inertia::middleware(HandleInertiaRequests));
                });
        })
}

pub fn create() -> Application {
    configure().create()
}
