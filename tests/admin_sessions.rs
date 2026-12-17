use std::future::poll_fn;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use std::task::Poll;

use app::models::{AdminUser, Role, User};
use app::testing::{SERVER_CONNECTION, on_committed_database, on_empty_database};
use laravel::auth::Auth;
use laravel::db::DatabaseError;
use laravel::model::{create, update};
use laravel::routing::Bound;
use laravel::testing::prelude::*;
use laravel::testing::{TestRequest, TestResponse};
use laravel::time::ToSpan;
use laravel::{db, hash, task};
use serde_json::Value;
use tempfile::TempDir;
use tokio::sync::Semaphore;

const CREATE: &str = "/admin-era/create/adminusers";
const CREATED_EMAIL: &str = "created@example.org";
const DASHBOARD: &str = "/admin-era";
const LOGIN: &str = "/admin-era/login";
const LOGOUT: &str = "/admin-era/logout";
const PASSWORD: &str = "Str0ng!Passw0rd";
const NEW_PASSWORD: &str = "An0ther!Passw0rd";
const ADMIN_SESSION: &str = "_auth.admin";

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

async fn creation_form() -> laravel::Result<Value> {
    Ok(json!({
        "first_name": "Created",
        "last_name": "Late",
        "email": CREATED_EMAIL,
        "locale": "en",
        "role": [Role::su().first_or_fail().await?.id],
        "is_active": true,
        "password": PASSWORD,
        "password_confirmation": PASSWORD,
    }))
}

fn row_url(admin_user: &AdminUser) -> String {
    format!("/admin-era/list/adminusers/{}", admin_user.id)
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

/// The save authenticates before it waits for its turn: acting as the Admin User read earlier stands for that wait.
#[laravel::test]
async fn a_save_authenticated_before_a_password_change_is_refused(app: Application) -> laravel::Result<()> {
    let (ada, grace) = (superuser().await?, superuser().await?);
    let before_the_change = AdminUser::with_roles()
        .filter(AdminUser::id.eq(ada.id))
        .first_or_fail()
        .await?;
    let login = log_in(&app, &ada).await;
    let changed = save(&app, &login, &ada, Some(NEW_PASSWORD)).await?;
    changed.assert_redirect_to(edit_url(&ada));

    for target in [&ada, &grace] {
        let stored = AdminUser::find_or_fail(target.id).await?;
        let form = edit_form(target, Some("Th1rd!Passw0rd")).await?;
        let late = |accept| {
            with_token(app.put(edit_url(target)), &changed)
                .acting_as(&before_the_change)
                .json(&form)
                .header("accept", accept)
                .header("x-inertia", "true")
        };

        let page = late("text/html, application/xhtml+xml").await;
        // A browser would repeat the PUT on the login after a 302.
        page.assert_status(303).assert_redirect_to(LOGIN);
        assert_eq!(page.session(ADMIN_SESSION), changed.session(ADMIN_SESSION));
        late("application/json").await.assert_status(401);

        let kept = AdminUser::find_or_fail(target.id).await?;
        assert!(kept.password == stored.password);
        assert_eq!(kept.first_name, stored.first_name);
    }

    let accomplice = AdminUser::factory().su().inactive().create().await?;
    for late in [
        app.post(CREATE).json(creation_form().await?),
        app.patch(row_url(&accomplice)).json(json!({ "is_active": true })),
    ] {
        with_token(late, &changed)
            .acting_as(&before_the_change)
            .await
            .assert_status(401);
    }
    app.assert_database_missing("admin_users", json!({ "email": CREATED_EMAIL }))
        .await;
    assert!(!AdminUser::find_or_fail(accomplice.id).await?.is_active);

    Ok(())
}

static READ_COMMITTED_DATABASE: LazyLock<String> = LazyLock::new(database_name);
static REPEATABLE_READ_DATABASE: LazyLock<String> = LazyLock::new(database_name);

fn database_name() -> String {
    format!("eracms_test_{}", laravel::str::uuid().simple())
}

fn with_read_committed() -> Application {
    on_committed_database(&READ_COMMITTED_DATABASE).create()
}

fn with_repeatable_read() -> Application {
    on_committed_database(&REPEATABLE_READ_DATABASE).create()
}

async fn on_server(statement: String) -> laravel::Result<()> {
    let server = db::connection(SERVER_CONNECTION)?;
    let query = server.query(db::AssertSqlSafe(statement));
    task::timeout(30.seconds(), query.statement()).await?.map(drop)
}

/// Here the write has authenticated and waits for the lock when the password change commits, so checking the actor
/// before the lock would let it through.
#[laravel::test(app = with_read_committed)]
async fn a_write_waiting_for_the_lock_is_refused_once_the_password_change_commits(
    app: Application,
) -> laravel::Result<()> {
    refuse_waiting_writes(&app, &READ_COMMITTED_DATABASE, "read committed", |response| {
        response.assert_status(401);
    })
    .await
}

/// The waiting transaction still sees the old password, so PostgreSQL has to refuse it instead, with SQLSTATE 40001.
#[laravel::test(app = with_repeatable_read)]
async fn a_write_waiting_for_the_lock_under_repeatable_read_fails_once_the_password_change_commits(
    app: Application,
) -> laravel::Result<()> {
    refuse_waiting_writes(&app, &REPEATABLE_READ_DATABASE, "repeatable read", |response| {
        response
            .assert_status(500)
            .assert_error_where(|error: &DatabaseError| {
                matches!(error, DatabaseError::Database(server) if server.code.as_deref() == Some("40001"))
            });
    })
    .await
}

async fn refuse_waiting_writes(
    app: &Application,
    name: &str,
    isolation: &str,
    assert_refused: fn(&TestResponse),
) -> laravel::Result<()> {
    // Fails if the database exists, so everything below only touches one this test created.
    on_server(format!("CREATE DATABASE {name}")).await?;

    let mut test = pin!(task::timeout(60.seconds(), async {
        on_server(format!(
            "ALTER DATABASE {name} SET default_transaction_isolation TO '{isolation}'"
        ))
        .await?;
        writes_overtaken_by_a_password_change(app, name, assert_refused).await
    }));
    let outcome = poll_fn(|context| {
        // A panic must not skip the cleanup.
        match catch_unwind(AssertUnwindSafe(|| test.as_mut().poll(context))) {
            Ok(progress) => progress.map(Ok),
            Err(panic) => Poll::Ready(Err(panic)),
        }
    })
    .await;

    // `FORCE` closes the connections that a panic or the time limit left open.
    let dropped = on_server(format!("DROP DATABASE {name} WITH (FORCE)")).await;
    outcome.unwrap_or_else(|panic| resume_unwind(panic))??;
    dropped
}

async fn writes_overtaken_by_a_password_change(
    app: &Application,
    name: &str,
    assert_refused: fn(&TestResponse),
) -> laravel::Result<()> {
    let connected = db::query!("SELECT current_database()::text").scalar::<String>().await?;
    assert_eq!(connected.as_deref(), Some(name));
    app.command("migrate --force").await.assert_successful();

    let grace = superuser().await?;
    let accomplice = AdminUser::factory().su().inactive().create().await?;
    for write in [
        app.put(edit_url(&grace))
            .json(edit_form(&grace, Some(NEW_PASSWORD)).await?),
        app.post(CREATE).json(creation_form().await?),
        app.patch(row_url(&accomplice)).json(json!({ "is_active": true })),
    ] {
        let mut ada = superuser().await?;
        let session = log_in(app, &ada).await;
        let locked = Semaphore::new(0);
        let change = db::transaction(async |_| {
            Role::su().lock_for_update().first_or_fail().await?;
            update!(ada { password: NEW_PASSWORD }).await?;
            locked.add_permits(1);
            someone_waits_for_the_role().await
        });
        let late = async {
            locked.acquire().await?.forget();
            Ok(with_token(write, &session).await)
        };
        let ((), response) = tokio::try_join!(change, late)?;
        assert_refused(&response);
    }

    let grace = AdminUser::find_or_fail(grace.id).await?;
    assert!(hash::check(PASSWORD, &grace.password).await);
    assert!(!AdminUser::find_or_fail(accomplice.id).await?.is_active);
    app.assert_database_missing("admin_users", json!({ "email": CREATED_EMAIL }))
        .await;

    Ok(())
}

/// Returns once PostgreSQL reports a connection blocked on the `su` role. The test's time limit ends the wait.
async fn someone_waits_for_the_role() -> laravel::Result<()> {
    // Inside the transaction `pg_stat_activity` would keep repeating its first answer.
    let observer = db::default_connection()?.outside_transaction();
    loop {
        let waiting = observer
            .query(
                "SELECT count(*) FROM pg_stat_activity WHERE datname = current_database() \
                 AND wait_event_type = 'Lock' AND query ILIKE '%from \"roles\"%for update%'",
            )
            .scalar::<i64>()
            .await?;
        if waiting == Some(1) {
            return Ok(());
        }
        task::sleep(10.milliseconds()).await;
    }
}

const REPLICA: &str = "replica.sqlite";

fn with_a_replica() -> Application {
    let directory = tempfile::tempdir().expect("a temporary directory");
    let url = |file| {
        format!(
            "sqlite://{}?mode=rwc&journal_mode=delete",
            directory.path().join(file).display()
        )
    };
    let (writer, replica) = (url("writer.sqlite"), url(REPLICA));
    on_empty_database("testing")
        .with_envs([("DATABASE_URL", writer), ("DB_READ_HOSTS", replica)])
        // The application owns the directory, which goes away with it.
        .with_services(|app| {
            app.instance(directory);
        })
        .create()
}

#[laravel::test(app = with_a_replica)]
async fn a_replica_behind_the_password_change_lets_nobody_in_with_the_old_password(
    app: Application,
) -> laravel::Result<()> {
    app.command("migrate --force").await.assert_successful();
    let mut ada = superuser().await?;
    let replica = app.resolve::<TempDir>().await.path().join(REPLICA);
    let replica = replica.display().to_string();
    db::query!("VACUUM INTO {replica}").statement().await?;
    let before_the_change = log_in(&app, &ada).await;

    update!(ada { password: NEW_PASSWORD }).await?;
    // A scope of its own, since this one reads the writer after its writes.
    let behind = app.scope(async || AdminUser::find_or_fail(ada.id).await).await?;
    assert!(hash::check(PASSWORD, &behind.password).await);

    assert_logged_out(&app, &before_the_change).await;
    let login = async |password| {
        app.post(LOGIN)
            .from(LOGIN)
            .form([("email", ada.email.as_str()), ("password", password)])
            .await
    };
    login(PASSWORD).await.assert_redirect_to(LOGIN);
    let after_the_change = login(NEW_PASSWORD).await;
    after_the_change.assert_redirect_to(DASHBOARD);
    assert_logged_in(&app, &after_the_change).await;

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
    let row = row_url(&grace);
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

/// The website has no login page yet, so these routes log a User in and name them through the framework's guard.
fn with_website_login() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get(
                    "/website-login/{user}",
                    async |auth: Auth<User>, Bound(user): Bound<User>| auth.login(&user).await,
                );
                route.get("/website-user", async |auth: Auth<User>| -> laravel::Result<String> {
                    let user = auth.user().await?;
                    Ok(user.map_or_else(|| "guest".to_owned(), |user| user.email))
                });
            });
        })
        .create()
}

#[laravel::test(app = with_website_login)]
async fn ending_an_admin_session_leaves_the_website_login_untouched(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let ada = superuser().await?;
    let website_user = async |session: &TestResponse| {
        let response = app.get("/website-user").with_cookies_from(session).await;
        response.assert_ok();
        response.text()
    };

    let login = log_in(&app, &ada).await;
    assert_eq!(website_user(&login).await, "guest");
    let both = app
        .get(format!("/website-login/{}", user.id))
        .with_cookies_from(&login)
        .await;
    both.assert_successful();
    assert_logged_in(&app, &both).await;
    assert_eq!(website_user(&both).await, user.email);

    let mut changed = AdminUser::find_or_fail(ada.id).await?;
    update!(changed { password: NEW_PASSWORD }).await?;
    let ended = app.get(DASHBOARD).with_cookies_from(&both).await;
    ended.assert_redirect_to(LOGIN);
    assert_eq!(website_user(&ended).await, user.email);

    let login = app
        .post(LOGIN)
        .with_cookies_from(&ended)
        .form([("email", ada.email.as_str()), ("password", NEW_PASSWORD)])
        .await;
    login.assert_redirect_to(DASHBOARD);
    let logout = with_token(app.post(LOGOUT), &login).await;
    logout.assert_redirect_to(LOGIN);
    assert_eq!(logout.session(ADMIN_SESSION), None::<&Value>);
    assert_eq!(website_user(&logout).await, user.email);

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
