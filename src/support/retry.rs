use std::future::Future;
use std::time::Duration;

/// Network faults worth retrying: the service is unreachable, not unhappy with us.
pub fn is_transient_network_error(message: &str) -> bool {
    let message = message.to_lowercase();

    [
        "eai_again",
        "enotfound",
        "econnreset",
        "econnrefused",
        "etimedout",
        "socket hang up",
        "network",
        "dns error",
        "connection refused",
        "connection reset",
        "timed out",
        "timeout",
        "tcp connect error",
    ]
    .iter()
    .any(|needle| message.contains(needle))
}

/// `min(1000 * 2^(attempt-1), 15000)` milliseconds, with `attempt` 1-indexed.
pub fn backoff_ms(attempt: u32) -> u64 {
    let exponent = attempt.saturating_sub(1).min(4);
    (1_000u64 << exponent).min(15_000)
}

/// Retries `action` while its error looks like a transient network failure.
pub async fn with_transient_retry<T, E, F, Fut>(label: &str, attempts: u32, action: F) -> Result<T, E>
where
    E: std::fmt::Display,
    F: Fn() -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    let mut attempt = 1;

    loop {
        match action().await {
            Ok(value) => return Ok(value),
            Err(error) => {
                let message = error.to_string();

                if attempt >= attempts || !is_transient_network_error(&message) {
                    return Err(error);
                }

                let delay = backoff_ms(attempt);
                tracing::warn!(
                    step = label,
                    attempt,
                    attempts,
                    retry_in_ms = delay,
                    error = %message,
                    "Transient failure, retrying"
                );
                tokio::time::sleep(Duration::from_millis(delay)).await;
                attempt += 1;
            }
        }
    }
}
