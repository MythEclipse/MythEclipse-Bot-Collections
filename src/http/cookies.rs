use std::time::Duration;

use laravel::cookie::{Cookie, SameSite};
use laravel::time::ExactDuration;

/// An authentication cookie with the attributes the dashboard has always used:
/// HttpOnly, SameSite=Lax, scoped to the whole site, Secure on an https origin.
pub fn auth_cookie(name: &str, value: impl Into<String>, max_age_secs: i64, secure: bool) -> Cookie {
    let lifetime = Duration::from_secs(max_age_secs.max(0) as u64);

    Cookie::new(name, value)
        .max_age(ExactDuration::from(lifetime))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .secure(secure)
}

/// An expired cookie with the same path and domain as [`auth_cookie`], so the
/// browser drops the original.
pub fn clear_cookie(name: &str, secure: bool) -> Cookie {
    Cookie::new(name, "")
        .max_age(ExactDuration::from(Duration::from_secs(0)))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .secure(secure)
}
