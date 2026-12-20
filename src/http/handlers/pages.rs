use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::Settings;
use crate::http::handlers::{admin, auth};
use crate::services::catalog::bot_products;

#[laravel::query]
pub struct DashboardQuery {
    pub auth: Option<String>,
}

pub async fn landing() -> Page {
    inertia::render("Landing", props! { products => bot_products() })
}

pub async fn dashboard(request: Request) -> Page {
    let settings = Settings::from_config();
    let query = request
        .query::<DashboardQuery>()
        .await
        .unwrap_or(DashboardQuery { auth: None });
    let session = auth::current_session(&request, &settings);

    let mut overview = None;
    let mut overview_error = None;
    let mut roles = None;
    let mut roles_error = None;

    if session.is_some() {
        match admin::load_overview(&settings).await {
            Ok(value) => overview = Some(value),
            Err(message) => overview_error = Some(message),
        }

        match admin::load_roles(&settings).await {
            Ok(value) => roles = Some(value),
            Err(message) => roles_error = Some(message),
        }
    }

    let guild_id = overview
        .as_ref()
        .map(|overview| overview.guild_id.clone())
        .or_else(|| settings.discord_guild_id.clone());

    inertia::render(
        "Dashboard",
        props! {
            signedIn => session.is_some(),
            user => session.as_ref().map(|session| session.user.clone()),
            auth => query.auth,
            overview,
            overviewError => overview_error,
            roles,
            rolesError => roles_error,
            guildId => guild_id,
        },
    )
}

pub async fn legal_privacy(Params(slug): Params<String>) -> Page {
    inertia::render("LegalDocument", props! { slug, kind => "privacy" })
}

pub async fn legal_terms(Params(slug): Params<String>) -> Page {
    inertia::render("LegalDocument", props! { slug, kind => "terms" })
}
