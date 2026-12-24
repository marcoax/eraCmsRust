use std::process::ExitCode;

// mimalloc handles a server's many small, short-lived allocations across threads faster than the system allocator...
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    // Read before `run` exports `.env` to the process.
    let installation = app::Installation::current();
    app::configure()
        .with_services(|app| {
            app.instance(installation);
        })
        .run()
}
