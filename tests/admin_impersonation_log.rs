//! The log lines of an impersonation. Alone in its file: a test running beside it would register the log call sites
//! without its subscriber, and `tracing` would then skip them.

mod common;

use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

use app::models::AdminUser;
use common::{authenticated, logged_in};
use laravel::model::create;
use laravel::testing::prelude::*;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[laravel::test]
async fn the_start_and_the_end_are_logged_with_both_ids(app: Application) -> laravel::Result<()> {
    let session = logged_in(&app).await?;
    let operator = AdminUser::find_active_by_email("ada@example.com").await?.expect("Ada");
    let target = create!(AdminUser::factory().role("admin") { first_name: "Grace" }).await?;
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let guard = tracing::subscriber::set_default(subscriber);

    let url = format!("/admin-era/impersonate/adminusers/{}", target.id);
    let started = authenticated(app.post(url), &session).await;
    authenticated(app.post("/admin-era/impersonate/stop"), &started).await;

    drop(guard);
    let log = String::from_utf8(captured.0.lock().unwrap_or_else(PoisonError::into_inner).clone())?;
    for message in ["Impersonation started", "Impersonation stopped"] {
        let line = log.lines().find(|line| line.contains(message)).expect(message);
        assert!(line.contains(" INFO "), "{line}");
        assert!(line.contains(&format!("impersonator_id={}", operator.id)), "{line}");
        assert!(line.contains(&format!("impersonated_id={}", target.id)), "{line}");
        assert!(!line.contains("Grace") && !line.contains(&target.email), "{line}");
    }
    Ok(())
}
