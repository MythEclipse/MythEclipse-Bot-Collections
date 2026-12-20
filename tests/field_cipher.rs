use app::services::field_cipher::FieldCipher;
use serde::Deserialize;

#[derive(Deserialize)]
struct Fixture {
    key: String,
    guild_id: String,
    user_id: String,
    ciphertext: String,
    blind_index: String,
}

fn fixture() -> Fixture {
    serde_json::from_str(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/ciphertext-v1.json"
        ))
        .unwrap(),
    )
    .unwrap()
}

const KEY: &str = "booster-role-test-encryption-key";

#[test]
fn rejects_an_empty_secret() {
    assert!(FieldCipher::new("").is_err());
    assert!(FieldCipher::new("   ").is_err());
}

#[test]
fn encrypts_and_decrypts_a_value_bound_to_its_context() {
    let cipher = FieldCipher::new(KEY).unwrap();
    let stored = cipher.encrypt("352042144430817281", "1206212469148749834").unwrap();

    assert!(stored.starts_with("v1:"));
    assert!(FieldCipher::is_encrypted(&stored));
    assert_eq!(
        cipher.decrypt(&stored, "1206212469148749834").as_deref(),
        Some("352042144430817281")
    );
}

#[test]
fn a_ciphertext_from_another_guild_does_not_decrypt() {
    let cipher = FieldCipher::new(KEY).unwrap();
    let stored = cipher.encrypt("352042144430817281", "guild-a").unwrap();

    assert_eq!(cipher.decrypt(&stored, "guild-b"), None);
}

#[test]
fn a_tampered_ciphertext_does_not_decrypt() {
    let cipher = FieldCipher::new(KEY).unwrap();
    let stored = cipher.encrypt("352042144430817281", "guild-a").unwrap();
    let mut parts: Vec<String> = stored.split(':').map(str::to_owned).collect();
    let mut ciphertext = parts[3].clone().into_bytes();
    ciphertext[0] = if ciphertext[0] == b'A' { b'B' } else { b'A' };
    parts[3] = String::from_utf8(ciphertext).unwrap();

    assert_eq!(cipher.decrypt(&parts.join(":"), "guild-a"), None);
}

#[test]
fn a_different_key_does_not_decrypt() {
    let cipher = FieldCipher::new(KEY).unwrap();
    let other = FieldCipher::new("a-different-test-key").unwrap();
    let stored = cipher.encrypt("352042144430817281", "guild-a").unwrap();

    assert_eq!(other.decrypt(&stored, "guild-a"), None);
}

#[test]
fn every_encryption_uses_a_fresh_iv() {
    let cipher = FieldCipher::new(KEY).unwrap();
    let first = cipher.encrypt("user", "guild").unwrap();
    let second = cipher.encrypt("user", "guild").unwrap();

    assert_ne!(first, second);
    assert_eq!(cipher.decrypt(&first, "guild").as_deref(), Some("user"));
    assert_eq!(cipher.decrypt(&second, "guild").as_deref(), Some("user"));
}

#[test]
fn malformed_values_are_not_encrypted_and_do_not_decrypt() {
    assert!(!FieldCipher::is_encrypted("352042144430817281"));
    assert!(!FieldCipher::is_encrypted("v2:a:b:c"));

    let cipher = FieldCipher::new(KEY).unwrap();
    assert_eq!(cipher.decrypt("not a ciphertext", "guild"), None);
    assert_eq!(cipher.decrypt("v1:abc:def", "guild"), None);
    assert_eq!(cipher.decrypt("v1:!!:!!:!!", "guild"), None);
}

#[test]
fn blind_index_is_scoped_per_guild_and_matches_node() {
    let cipher = FieldCipher::new(KEY).unwrap();
    let fixture = fixture();

    assert_eq!(
        cipher.blind_index(&fixture.guild_id, &fixture.user_id),
        fixture.blind_index
    );
    assert_ne!(cipher.blind_index("other-guild", &fixture.user_id), fixture.blind_index);
    assert_eq!(fixture.blind_index.len(), 64);
}

#[test]
fn decrypts_ciphertext_produced_by_the_typescript_implementation() {
    let cipher = FieldCipher::new(&fixture().key).unwrap();
    let fixture = fixture();

    assert_eq!(
        cipher.decrypt(&fixture.ciphertext, &fixture.guild_id).as_deref(),
        Some(fixture.user_id.as_str())
    );
    assert!(FieldCipher::is_encrypted(&fixture.ciphertext));
}
