use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    // The legacy units set PORT; the framework reads SERVER_PORT. Honour PORT when
    // SERVER_PORT is not set. Safe here: this runs before the runtime starts and no
    // other thread exists yet.
    if std::env::var_os("SERVER_PORT").is_none()
        && let Some(port) = std::env::var_os("PORT")
    {
        // SAFETY: single-threaded, before any thread or async runtime is spawned.
        unsafe { std::env::set_var("SERVER_PORT", port) };
    }

    app::configure().run()
}
