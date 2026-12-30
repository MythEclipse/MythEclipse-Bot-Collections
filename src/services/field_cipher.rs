use aes_gcm::aead::consts::U12;
use aes_gcm::aead::{Aead, Generate, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use hmac::{Hmac, Mac};
use sha2::Sha256;

const VERSION: &str = "v1";
const IV_BYTES: usize = 12;
const TAG_BYTES: usize = 16;
const KEY_BYTES: usize = 32;
const SALT: &[u8] = b"mytheclipse.booster-role.user-id";
const SCRYPT_LOG_N: u8 = 14;
const SCRYPT_R: u32 = 8;
const SCRYPT_P: u32 = 1;

/// Field-level encryption for the one personal identifier this bot stores: the
/// Discord user id of a booster.
///
/// AES-256-GCM detects tampering, every record carries its own random IV, and the
/// guild id is bound in as additional authenticated data so a ciphertext lifted
/// from one server cannot be replayed into another. The stored format matches the
/// TypeScript implementation byte for byte (`v1:<iv>:<tag>:<ciphertext>`, base64),
/// so rows written before the migration keep decrypting.
///
/// The key derivation and blind index are deterministic across restarts: the input
/// is a high-entropy secret from the secrets manager, not a user-chosen password.
#[derive(Clone)]
pub struct FieldCipher {
    key: [u8; KEY_BYTES],
    index_key: Vec<u8>,
}

impl std::fmt::Debug for FieldCipher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FieldCipher").field("key", &"<redacted>").finish()
    }
}

impl FieldCipher {
    pub fn new(secret: &str) -> Result<Self, String> {
        if secret.trim().is_empty() {
            return Err("BOOSTER_ENCRYPTION_KEY is required to store personal data".to_owned());
        }

        let params = scrypt::Params::new(SCRYPT_LOG_N, SCRYPT_R, SCRYPT_P)
            .map_err(|error| format!("invalid scrypt parameters: {error}"))?;
        let mut key = vec![0u8; KEY_BYTES];
        scrypt::scrypt(secret.as_bytes(), SALT, &params, &mut key)
            .map_err(|error| format!("key derivation failed: {error}"))?;
        let key: [u8; KEY_BYTES] = key.try_into().map_err(|_| "derived key length mismatch".to_owned())?;

        Ok(Self {
            key,
            index_key: secret.as_bytes().to_vec(),
        })
    }

    /// Encrypts `plaintext`, binding it to `context` (the guild id). The context
    /// is authenticated but not stored, so decryption must supply the same value.
    pub fn encrypt(&self, plaintext: &str, context: &str) -> Result<String, String> {
        let cipher = Aes256Gcm::new_from_slice(&self.key).map_err(|error| error.to_string())?;
        let nonce_bytes: [u8; IV_BYTES] = Generate::generate();
        let nonce = Nonce::<U12>::try_from(nonce_bytes.as_slice()).map_err(|error| error.to_string())?;

        let mut sealed = cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: plaintext.as_bytes(),
                    aad: context.as_bytes(),
                },
            )
            .map_err(|error| format!("encryption failed: {error}"))?;

        let tag_start = sealed.len().saturating_sub(TAG_BYTES);
        let tag: Vec<u8> = sealed.drain(tag_start..).collect();

        Ok(format!(
            "{VERSION}:{}:{}:{}",
            STANDARD.encode(nonce_bytes),
            STANDARD.encode(tag),
            STANDARD.encode(&sealed)
        ))
    }

    /// Reverses `encrypt`. Returns `None` for a value this key cannot authenticate,
    /// rather than failing: a single unreadable row must not take down a cleanup
    /// sweep, and the caller decides what a missing value means.
    pub fn decrypt(&self, stored: &str, context: &str) -> Option<String> {
        let parts: Vec<&str> = stored.split(':').collect();
        if parts.len() != 4 || parts[0] != VERSION {
            return None;
        }

        let iv = STANDARD.decode(parts[1]).ok()?;
        let tag = STANDARD.decode(parts[2]).ok()?;
        let ciphertext = STANDARD.decode(parts[3]).ok()?;
        if iv.len() != IV_BYTES || tag.len() != TAG_BYTES {
            return None;
        }

        let nonce = Nonce::<U12>::try_from(iv.as_slice()).ok()?;
        let mut combined = ciphertext;
        combined.extend_from_slice(&tag);

        let cipher = Aes256Gcm::new_from_slice(&self.key).ok()?;
        let plaintext = cipher
            .decrypt(
                &nonce,
                Payload {
                    msg: &combined,
                    aad: context.as_bytes(),
                },
            )
            .ok()?;

        String::from_utf8(plaintext).ok()
    }

    /// True when `value` already looks like output of `encrypt`.
    pub fn is_encrypted(value: &str) -> bool {
        let parts: Vec<&str> = value.split(':').collect();
        parts.len() == 4 && parts[0] == VERSION
    }

    /// Keyed, per-guild hash used to look a member's row up without storing the
    /// plaintext id: hex HMAC-SHA256 of `"{guild_id}:{user_id}"`.
    pub fn blind_index(&self, guild_id: &str, user_id: &str) -> String {
        let mut mac =
            <Hmac<Sha256> as hmac::KeyInit>::new_from_slice(&self.index_key).expect("HMAC accepts keys of any size");
        mac.update(format!("{guild_id}:{user_id}").as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }
}
