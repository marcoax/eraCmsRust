use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::models::{AdminUser, Role, User};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::{db, hash};
use serde_json::Value;

const DASHBOARD: &str = "/admin-era";
const LOGIN: &str = "/admin-era/login";
const LOGOUT: &str = "/admin-era/logout";
const PASSWORD: &str = "Str0ng!Passw0rd";
const NEW_PASSWORD: &str = "An0ther!Passw0rd";
const ADMIN_SESSION: &str = "_auth.admin";
const WEBSITE_SESSION: &str = "_auth.web";

async fn superuser() -> laravel::Result<AdminUser> {
    create!(AdminUser::factory().su() { password: PASSWORD }).await
}

async fn log_in(app: &Application, admin_user: &AdminUser) -> TestResponse {
    let login = app
        .post(LOGIN)
        .from(LOGIN)
        .form([("email", admin_user.email.as_str()), ("password", PASSWORD)])
        .await;
    login.assert_redirect_to(DASHBOARD);
    login
}

fn with_token(request: TestRequest, session: &TestResponse) -> TestRequest {
    request
        .with_cookies_from(session)
        .header("X-CSRF-TOKEN", session.cookie("XSRF-TOKEN").unwrap())
}

fn edit_url(admin_user: &AdminUser) -> String {
    format!("/admin-era/edit/adminusers/{}", admin_user.id)
}

/// The edit form of `admin_user` with another first name, and a new password when given.
async fn edit_form(admin_user: &AdminUser, password: Option<&str>) -> laravel::Result<Value> {
    Ok(json!({
        "first_name": "Renamed",
        "last_name": admin_user.last_name,
        "email": admin_user.email,
        "locale": "en",
        "role": [Role::su().first_or_fail().await?.id],
        "is_active": true,
        "password": password,
        "password_confirmation": password,
    }))
}

async fn save(
    app: &Application,
    session: &TestResponse,
    target: &AdminUser,
    password: Option<&str>,
) -> laravel::Result<TestResponse> {
    let form = edit_form(target, password).await?;
    Ok(with_token(app.put(edit_url(target)), session).json(form).await)
}

async fn assert_logged_in(app: &Application, session: &TestResponse) {
    app.get(DASHBOARD).with_cookies_from(session).await.assert_ok();
}

async fn assert_logged_out(app: &Application, session: &TestResponse) {
    app.get(DASHBOARD)
        .with_cookies_from(session)
        .await
        .assert_redirect_to(LOGIN);
    // The login must open, or the two pages would redirect to each other.
    app.get(LOGIN).with_cookies_from(session).await.assert_ok();
}

#[laravel::test]
async fn changing_the_own_password_keeps_this_session_and_ends_the_others(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let here = log_in(&app, &ada).await;
    let elsewhere = log_in(&app, &ada).await;
    assert_logged_in(&app, &elsewhere).await;

    let saved = save(&app, &here, &ada, Some(NEW_PASSWORD)).await?;

    saved.assert_redirect_to(edit_url(&ada));
    let stored = AdminUser::find_or_fail(ada.id).await?;
    assert!(hash::check(NEW_PASSWORD, &stored.password).await);
    assert_logged_in(&app, &saved).await;
    assert_logged_out(&app, &elsewhere).await;
    // The session kept by the first change can still write, and change the password again.
    let saved_again = save(&app, &saved, &ada, Some(PASSWORD)).await?;
    saved_again.assert_redirect_to(edit_url(&ada));
    assert_logged_in(&app, &saved_again).await;

    Ok(())
}

#[laravel::test]
async fn changing_the_password_of_another_admin_user_ends_only_their_sessions(app: Application) -> laravel::Result<()> {
    let (ada, grace) = (superuser().await?, superuser().await?);
    let ada_session = log_in(&app, &ada).await;
    let grace_session = log_in(&app, &grace).await;
    assert_logged_in(&app, &grace_session).await;

    let saved = save(&app, &ada_session, &grace, Some(NEW_PASSWORD)).await?;

    saved.assert_redirect_to(edit_url(&grace));
    assert_logged_in(&app, &saved).await;
    app.get(DASHBOARD)
        .with_cookies_from(&saved)
        .await
        .assert_inertia()
        .equals("adminUser.fullName", ada.full_name());
    assert_logged_out(&app, &grace_session).await;

    Ok(())
}

#[laravel::test]
async fn saving_without_a_new_password_ends_no_session(app: Application) -> laravel::Result<()> {
    let (ada, grace) = (superuser().await?, superuser().await?);
    let here = log_in(&app, &ada).await;
    let elsewhere = log_in(&app, &ada).await;
    let grace_session = log_in(&app, &grace).await;

    for target in [&ada, &grace] {
        save(&app, &here, target, None)
            .await?
            .assert_redirect_to(edit_url(target));
        assert_eq!(AdminUser::find_or_fail(target.id).await?.first_name, "Renamed");
    }

    for session in [&here, &elsewhere, &grace_session] {
        assert_logged_in(&app, session).await;
    }

    Ok(())
}

#[laravel::test]
async fn a_failed_password_change_leaves_every_session_as_it_was(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let here = log_in(&app, &ada).await;
    let elsewhere = log_in(&app, &ada).await;
    // Attaching the second role fails, after the password was written in the same transaction.
    let editor = create!(Role::factory() { name: "editor" }).await?;
    db::query!("ALTER TABLE admin_user_role ADD CONSTRAINT existing_roles_only CHECK (false) NOT VALID")
        .statement()
        .await?;
    let mut form = edit_form(&ada, Some(NEW_PASSWORD)).await?;
    form["role"].as_array_mut().unwrap().push(json!(editor.id));

    let failed = with_token(app.put(edit_url(&ada)), &here).json(form).await;

    failed.assert_status(500);
    assert_eq!(failed.session(ADMIN_SESSION), here.session(ADMIN_SESSION));
    assert_logged_in(&app, &here).await;
    assert_logged_in(&app, &elsewhere).await;

    Ok(())
}

#[laravel::test]
async fn the_session_keeps_a_fingerprint_and_never_the_password_hash(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;

    let login = log_in(&app, &ada).await;

    let kept = login.session(ADMIN_SESSION).expect("the login is in the session");
    assert_eq!(kept["id"], ada.id);
    let fingerprint = kept["password_fingerprint"].as_str().expect("a fingerprint");
    assert_eq!(fingerprint.len(), 64);
    assert!(!kept.to_string().contains(ada.password.as_str()));

    Ok(())
}

#[laravel::test]
async fn a_missing_or_wrong_fingerprint_is_sent_to_the_login_for_pages_and_writes(
    app: Application,
) -> laravel::Result<()> {
    let (ada, grace) = (superuser().await?, superuser().await?);
    let session = log_in(&app, &ada).await;
    let grace_session = log_in(&app, &grace).await;
    let of_grace = &grace_session.session(ADMIN_SESSION).unwrap()["password_fingerprint"];
    let row = format!("/admin-era/list/adminusers/{}", grace.id);
    let write = |name| with_token(app.patch(&row), &session).form([("first_name", name)]);
    // The same write succeeds with the fingerprint left alone.
    write("Allowed").await;
    assert_eq!(AdminUser::find_or_fail(grace.id).await?.first_name, "Allowed");

    for login in [
        // As sessions were before the fingerprint.
        json!({ "id": ada.id }),
        json!({ "id": ada.id, "password_fingerprint": null }),
        json!({ "id": ada.id, "password_fingerprint": "" }),
        json!({ "id": ada.id, "password_fingerprint": "not hex" }),
        json!({ "id": ada.id, "password_fingerprint": "0".repeat(64) }),
        json!({ "id": ada.id, "password_fingerprint": of_grace }),
    ] {
        let forged = json!({ ADMIN_SESSION: login });
        for url in [DASHBOARD, "/admin-era/list/adminusers"] {
            app.get(url).with_session(&forged).await.assert_redirect_to(LOGIN);
        }
        app.get(LOGIN).with_session(&forged).await.assert_ok();
        app.get(DASHBOARD)
            .with_session(&forged)
            .header("accept", "application/json")
            .await
            .assert_status(401);
        write("Refused").with_session(&forged).await.assert_redirect_to(LOGIN);
        assert_eq!(AdminUser::find_or_fail(grace.id).await?.first_name, "Allowed");
    }

    Ok(())
}

#[laravel::test]
async fn a_session_whose_id_now_belongs_to_another_admin_user_is_refused(app: Application) -> laravel::Result<()> {
    let ada = superuser().await?;
    let session = log_in(&app, &ada).await;
    let id = ada.id;
    ada.delete().await?;
    // Even the same password gives another hash.
    let grace = create!(AdminUser::factory() { password: PASSWORD }).await?;
    db::table("admin_users")
        .filter(db::col("id").eq(grace.id))
        .update(db::values! { id: id })
        .await?;
    assert_eq!(AdminUser::active().first_or_fail().await?.id, id);

    assert_logged_out(&app, &session).await;

    Ok(())
}

#[laravel::test]
async fn ending_an_admin_session_leaves_the_website_login_untouched(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let website_login = json!({ "id": user.id, "fingerprint": "of the website user" });
    let ada = superuser().await?;
    let login = log_in(&app, &ada).await;
    let with_website_login = |request: TestRequest| request.with_session(json!({ WEBSITE_SESSION: website_login }));
    let assert_website_login = |response: &TestResponse| {
        response.assert_authenticated_as(&user);
        assert_eq!(response.session(WEBSITE_SESSION), Some(&website_login));
    };

    let kept = with_website_login(app.get(DASHBOARD).with_cookies_from(&login)).await;
    kept.assert_ok();
    assert_website_login(&kept);

    let mut changed = AdminUser::find_or_fail(ada.id).await?;
    update!(changed { password: NEW_PASSWORD }).await?;
    let ended = app.get(DASHBOARD).with_cookies_from(&kept).await;
    ended.assert_redirect_to(LOGIN);
    assert_website_login(&ended);

    update!(changed { password: PASSWORD }).await?;
    let login = log_in(&app, &ada).await;
    let logout = with_website_login(with_token(app.post(LOGOUT), &login)).await;
    logout.assert_redirect_to(LOGIN);
    assert_website_login(&logout);
    assert_eq!(logout.session(ADMIN_SESSION), None::<&Value>);

    Ok(())
}

#[laravel::test]
async fn checking_the_session_reads_the_admin_user_once(app: Application) -> laravel::Result<()> {
    let login = log_in(&app, &superuser().await?).await;
    let queries = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&queries);
    db::listen(move |query| {
        if query.sql.contains("\"admin_users\"") {
            counter.fetch_add(1, Ordering::SeqCst);
        }
    });

    assert_logged_in(&app, &login).await;

    assert_eq!(queries.load(Ordering::SeqCst), 1);

    Ok(())
}
