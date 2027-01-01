//! The log lines of an impersonation.

use std::io::Write;
use std::sync::{Arc, Mutex, PoisonError};

use crate::common::{PASSWORD, authenticated, logged_in};
use app::models::{AdminUser, AdminUserBuilder};
use laravel::model::{create, update};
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
async fn the_start_and_every_end_are_logged_with_both_ids(app: Application) -> laravel::Result<()> {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    // With only one dispatcher, tracing can cache another thread's disabled callsite for everyone.
    // Keep a second dispatcher alive so registration consults both, while capture stays thread-local.
    let _disabled = tracing::Dispatch::new(tracing::subscriber::NoSubscriber::new());
    let _guard = tracing::subscriber::set_default(subscriber);
    logged_in(&app).await?;
    let operator = AdminUser::query().by_email("ada@example.com").first_or_fail().await?;

    for end in ["stop", "interruption", "logout"] {
        let session = app
            .post("/admin-era/login")
            .from("/admin-era/login")
            .json(json!({ "email": operator.email, "password": PASSWORD }))
            .await;
        let mut target = create!(AdminUser::factory().role("admin") { first_name: "Grace" }).await?;
        captured.0.lock().unwrap_or_else(PoisonError::into_inner).clear();

        let url = format!("/admin-era/impersonate/adminusers/{}", target.id);
        let started = authenticated(app.post(url), &session).await;
        match end {
            "stop" => authenticated(app.post("/admin-era/impersonate/stop"), &started).await,
            "logout" => authenticated(app.post("/admin-era/logout"), &started).await,
            _ => {
                update!(target { is_active: false }).await?;
                app.get("/admin-era").with_cookies_from(&started).await
            }
        };

        let log = String::from_utf8(captured.0.lock().unwrap_or_else(PoisonError::into_inner).clone())?;
        for message in ["Impersonation started", "Impersonation stopped"] {
            let lines: Vec<_> = log.lines().filter(|line| line.contains(message)).collect();
            let [line] = lines[..] else {
                panic!("{end}: one \"{message}\" expected in {log}");
            };
            assert!(line.contains(" INFO "), "{line}");
            assert!(line.contains(&format!("impersonator_id={}", operator.id)), "{line}");
            assert!(line.contains(&format!("impersonated_id={}", target.id)), "{line}");
            assert!(!line.contains("Grace") && !line.contains(&target.email), "{line}");
        }
    }
    Ok(())
}
