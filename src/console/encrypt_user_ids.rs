use laravel::console::{Console, command};

use crate::config::Settings;
use crate::services::backfill::encrypt_user_ids;
use crate::services::field_cipher::FieldCipher;

/// Encrypt any plaintext stored user ids and fill the blind index. Idempotent.
#[command("booster-role:encrypt-user-ids")]
pub async fn encrypt_user_ids_command(console: &mut Console) -> laravel::Result<u8> {
    let settings = Settings::from_config();

    let Some(key) = settings.encryption_key.as_deref() else {
        console.error("BOOSTER_ENCRYPTION_KEY is required");
        return Ok(1);
    };

    let cipher = match FieldCipher::new(key) {
        Ok(cipher) => cipher,
        Err(error) => {
            console.error(error);
            return Ok(1);
        }
    };

    match encrypt_user_ids(&cipher).await {
        Ok(summary) => {
            console.info(format!(
                "encrypted={} skipped={} failed={}",
                summary.encrypted, summary.skipped, summary.failed
            ));
            Ok(0)
        }
        Err(error) => {
            console.error(error.to_string());
            Ok(1)
        }
    }
}
