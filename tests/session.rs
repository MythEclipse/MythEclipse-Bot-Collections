use app::services::session::{
    SESSION_COOKIE, SESSION_TTL_MS, STATE_COOKIE, STATE_TTL_SECONDS, Session, SessionUser, random_token, sign_session,
    verify_session,
};

const SECRET: &str = "booster-role-test-session-secret";

fn session(expires_at: i64) -> Session {
    Session {
        user: SessionUser {
            id: "123".to_owned(),
            name: "Admin".to_owned(),
        },
        expires_at,
    }
}

#[test]
fn cookie_names_and_ttls_are_the_published_contract() {
    assert_eq!(SESSION_COOKIE, "dcbot_session");
    assert_eq!(STATE_COOKIE, "dcbot_oauth_state");
    assert_eq!(SESSION_TTL_MS, 7 * 24 * 60 * 60 * 1000);
    assert_eq!(STATE_TTL_SECONDS, 600);
}

#[test]
fn a_signed_session_round_trips() {
    let token = sign_session(SECRET, &session(10_000));

    let verified = verify_session(SECRET, Some(&token), 9_999).unwrap();
    assert_eq!(verified.user.id, "123");
    assert_eq!(verified.user.name, "Admin");
    assert_eq!(verified.expires_at, 10_000);
}

#[test]
fn the_token_is_two_base64url_parts_and_carries_camel_case_json() {
    let token = sign_session(SECRET, &session(10_000));
    let parts: Vec<&str> = token.split('.').collect();

    assert_eq!(parts.len(), 2);
    assert!(!parts[0].contains('=') && !parts[0].contains('+') && !parts[0].contains('/'));
    let payload = base64::Engine::decode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, parts[0]).unwrap();
    let json = String::from_utf8(payload).unwrap();
    assert!(json.contains("\"expiresAt\":10000"), "payload: {json}");
    assert!(
        json.contains("\"user\":{\"id\":\"123\",\"name\":\"Admin\"}"),
        "payload: {json}"
    );
}

#[test]
fn a_session_signed_with_another_secret_is_rejected() {
    let token = sign_session("another-secret", &session(10_000));

    assert_eq!(verify_session(SECRET, Some(&token), 9_999), None);
}

#[test]
fn a_tampered_payload_or_signature_is_rejected() {
    let token = sign_session(SECRET, &session(10_000));
    let (payload, signature) = token.split_once('.').unwrap();

    let forged_payload = sign_session(SECRET, &session(99_999));
    let forged_payload = forged_payload.split('.').next().unwrap();
    assert_eq!(
        verify_session(SECRET, Some(&format!("{forged_payload}.{signature}")), 9_999),
        None
    );

    let mut flipped = signature.as_bytes().to_vec();
    flipped[0] = if flipped[0] == b'A' { b'B' } else { b'A' };
    let flipped = String::from_utf8(flipped).unwrap();
    assert_eq!(
        verify_session(SECRET, Some(&format!("{payload}.{flipped}")), 9_999),
        None
    );
}

#[test]
fn an_expired_session_is_rejected() {
    let token = sign_session(SECRET, &session(10_000));

    assert_eq!(verify_session(SECRET, Some(&token), 10_000), None);
    assert_eq!(verify_session(SECRET, Some(&token), 10_001), None);
    assert!(verify_session(SECRET, Some(&token), 9_999).is_some());
}

#[test]
fn missing_or_malformed_tokens_are_rejected() {
    assert_eq!(verify_session(SECRET, None, 0), None);
    assert_eq!(verify_session(SECRET, Some(""), 0), None);
    assert_eq!(verify_session(SECRET, Some("no-dot"), 0), None);
    assert_eq!(verify_session(SECRET, Some(".signature"), 0), None);
    assert_eq!(verify_session(SECRET, Some("payload."), 0), None);
    assert_eq!(verify_session(SECRET, Some("a.b.c"), 0), None);
    assert_eq!(verify_session(SECRET, Some("!!!.!!!"), 0), None);

    let not_json = base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, b"not json");
    let token = sign_session(SECRET, &session(10_000));
    let signature = token.split('.').nth(1).unwrap();
    assert_eq!(
        verify_session(SECRET, Some(&format!("{not_json}.{signature}")), 0),
        None
    );
}

#[test]
fn random_tokens_are_url_safe_and_unique() {
    let first = random_token(32);
    let second = random_token(32);

    assert_ne!(first, second);
    assert_eq!(first.len(), 43);
    assert!(!first.contains('+') && !first.contains('/') && !first.contains('='));
}
