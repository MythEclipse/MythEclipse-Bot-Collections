/// Milliseconds since the Unix epoch, read through the application clock so tests
/// can travel through time.
pub fn now_ms() -> i64 {
    laravel::now().timestamp().as_millisecond()
}
