use laravel::console::{Console, command};

use crate::discord::run_gateway;

/// Run the Discord gateway bot: slash commands, boost events and cleanup.
#[command("discord:gateway")]
pub async fn discord_gateway(console: &mut Console) -> laravel::Result<u8> {
    match run_gateway().await {
        Ok(()) => Ok(0),
        Err(error) => {
            console.error(format!("Fatal startup error: {error}"));
            Ok(1)
        }
    }
}
