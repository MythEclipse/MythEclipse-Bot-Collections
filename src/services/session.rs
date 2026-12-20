use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use subtle::ConstantTimeEq;

pub const SESSION_COOKIE: &str = "dcbot_session";
pub const STATE_COOKIE: &str = "dcbot_oauth_state";
pub const SESSION_TTL_MS: i64 = 7 * 24 * 60 * 60 * 1000;
pub const STATE_TTL_SECONDS: i64 = 600;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionUser {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub user: SessionUser,
    pub expires_at: i64,
}

/// `<base64url(json)>.<base64url(hmac)>` — stateless, so no session table.
pub fn sign_session(secret: &str, session: &Session) -> String {
    let payload = URL_SAFE_NO_PAD.encode(serde_json::to_vec(session).expect("a session always serializes"));
    let signature = URL_SAFE_NO_PAD.encode(sign(secret, &payload));

    format!("{payload}.{signature}")
}

pub fn verify_session(secret: &str, token: Option<&str>, now_ms: i64) -> Option<Session> {
    let token = token?;
    let mut parts = token.split('.');
    let payload = parts.next()?;
    let signature = parts.next()?;

    if payload.is_empty() || signature.is_empty() || parts.next().is_some() {
        return None;
    }

    let expected = sign(secret, payload);
    let given = URL_SAFE_NO_PAD.decode(signature).ok()?;

    if given.len() != expected.len() || !bool::from(given.ct_eq(&expected)) {
        return None;
    }

    let raw = URL_SAFE_NO_PAD.decode(payload).ok()?;
    let parsed: Session = serde_json::from_slice(&raw).ok()?;

    if parsed.expires_at <= now_ms {
        return None;
    }

    Some(parsed)
}

pub fn random_token(bytes: usize) -> String {
    let mut buffer = vec![0u8; bytes];
    rand::rng().fill_bytes(&mut buffer);
    URL_SAFE_NO_PAD.encode(buffer)
}

fn sign(secret: &str, payload: &str) -> Vec<u8> {
    let mut mac =
        <Hmac<Sha256> as hmac::KeyInit>::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any size");
    mac.update(payload.as_bytes());
    mac.finalize().into_bytes().to_vec()
}
