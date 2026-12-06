# Research: session auth for a separate Admin User in laravel-rust 0.2

Issue: [#2](https://github.com/marcoax/eraCmsRust/issues/2). Installed version: `laravel-rust 0.2.0` (`Cargo.lock`; `Cargo.toml` asks for `0.2`).

Sources are only the Markdown docs bundled with the crate and the crate source. Paths below are relative to the cargo registry: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`.

- `DOCS` = `laravel-rust-0.2.0/docs/`
- `HTTP` = `laravel-rust-http-0.2.0/src/`
- `CORE` = `laravel-rust-core-0.2.0/src/`
- `APP` = `laravel-rust-0.2.0/src/`

For the behaviour we want, eraCmsPhp has two session guards, `web` → `users` and `admin` → `admin` (`AdminUser`, table `adminusers`), in `eraCmsPhp/config/auth.php`. Admin routes live under `config('eraCms.admin.option.path')`, read from `ERACMS_ADMIN_PATH` and defaulting to `admin-era` (`eraCmsPhp/config/eraCms/admin/option.php:34`). In PHP, `su` is a **role** (`adminuser_role` pivot, `isSu()` = `hasRole('su')`), not a column.

## TL;DR

1. **You can't have a second session guard.** `AuthConfig::session` panics if it is called twice. The panic message says: *"an application has one session guard, so authenticate other users with a `RequestGuard`"* (`HTTP/auth/mod.rs:516-532`). The docs say the same thing: *"An application registers a single session guard for one user type"* (`DOCS/authentication.md:103`). The rule is also in the repo skill `.agents/skills/auth-and-authorization/SKILL.md`.
2. **The cleanest workaround that keeps AdminUser a separate table** is to leave the one session guard on the front-end `User`, which is what `src/app.rs` does today. Then authenticate `AdminUser` with a **`RequestGuard` that reads an admin id from the session under our own key**. Protect the admin group with `Authenticate::via::<AdminSession>()`. After that, `Authenticated<AdminUser>`, `Auth<AdminUser>::user()/can()/authorize()`, `request.user::<AdminUser>()` and `#[policy]` methods taking `&AdminUser` all work (`HTTP/auth/guard.rs:330-372`, `HTTP/auth/middleware.rs:97-161`).
3. **You write admin login and logout by hand**, using `hash::check`, `session.regenerate()`, `session.put(..)` and `session.invalidate()`. `Auth::<AdminUser>::attempt/login/logout/update_password` and `Passwords<AdminUser>` need a *session guard* for that type, so they fail with a 500 (`HTTP/auth/guard.rs:338-357`, `APP/auth/passwords.rs:108-115`).
4. **Hashing** is bcrypt and writes `$2y$` hashes. `check` also accepts `$2a$` and `$2b$`, so the existing eraCmsPhp `adminusers.password` hashes verify unchanged (`CORE/hash/mod.rs:38-100`, `APP/hash.rs`).
5. **Admin Path** is a custom config `Section` read in `with_routing(|routing, config| …)`. That closure receives the final `&Config`, and `route.prefix(&str)` takes any string (`APP/foundation/mod.rs:603-609`, `HTTP/routing/router.rs:309`, `DOCS/configuration.md:165-230`).
6. **`su` policy**: write a `#[policy]` on `&AdminUser`. Use a `before` hook that returns `Some(true)` for su. `before` must be synchronous (enforced by the macro), so if `su` stays a role, load it when the admin is resolved or check it in `async` abilities (`DOCS/authorization.md:194-262`, `laravel-rust-http-macros-0.2.0/src/policy.rs:82-91`).

## 1. The limitation: one session guard, one user type

- `DOCS/authentication.md:85-103` registers the guard with `auth.session::<model::Users<User>>()`, then says *"An application registers a single session guard for one user type. For roles such as administrators, store the role on your `User` model and check it in a policy."*
- `HTTP/auth/mod.rs:509-532`: `AuthConfig` holds `guard: Option<Arc<dyn ErasedGuard>>`. `session::<P>()` panics if `self.guard` is already `Some`, so this is enforced at startup, not just written down in the docs.
- The session key is fixed. `SESSION_KEY = "_auth.web"` (`HTTP/auth/mod.rs:609`), and `USER_ID_KEY = "_auth.web.id"` (`HTTP/session/mod.rs:514-516`). The `database` session store reads `USER_ID_KEY` to fill `sessions.user_id`, so admin sessions will **not** be recorded in that column.
- `Auth::<U>::create` needs `registry.find::<U>()`, which means the session guard must be for `U`. The only exception is a `RequestUser<U>` that a request guard has already put in the request extensions (`HTTP/auth/guard.rs:338-357`). Without either, it fails with the message *"no session guard logs in `AdminUser` … a `RequestGuard` authenticates other user types"* (`HTTP/auth/mod.rs:677-683`).

What does **not** work for `AdminUser` when the session guard belongs to `User`:

| API | Why | Source |
| --- | --- | --- |
| `Auth::<AdminUser>::attempt / validate / login / logout / update_password` | `self.stateful(..)?` needs the session-guard provider | `HTTP/auth/guard.rs:451-600` |
| `Passwords<AdminUser>` (reset links) | `registry.definition::<U>()?` | `APP/auth/passwords.rs:108-115` |
| `RedirectIfAuthenticated`, `Authenticate` (plain), `RequireVerifiedEmail` | They only look at the session guard | `HTTP/auth/middleware.rs:31-41,169-184,207-224` |
| Remember-me cookie, "logout other devices" fingerprint | These are part of the session guard | `DOCS/authentication.md:200-211,414-441` |
| `#[laravel::auth::page(login)]` for a second login page | There is a single `Pages` registry, and marking two handlers as `login` is a conflict | `HTTP/auth/mod.rs:556-571` |

Alternatives considered:

- **A. One guard on `AdminUser` only.** This would be the simplest option if the front end had no logins. It doesn't fit: eraCmsPhp has front-end user login (`routes/frontend/index.php:32`, `routes/api/user.php:33`).
- **B. Merge admins into `users` with an `is_admin` or role column.** The docs recommend this (`DOCS/authentication.md:103`), and you get `attempt`, remember-me, password reset and `RedirectIfAuthenticated` for free. The cost is a data-model change from the PHP app's separate `adminusers` table and its separate reset table.
- **C. Keep the separate `AdminUser` with a session-backed `RequestGuard`.** This is recommended if `adminusers` must stay separate, and it is described below. You give up remember-me, built-in reset and `attempt` for admins.

## 2. The AdminUser model

`#[derive(Authenticatable)]` reads `id`, `password` and `remember_token`. Both secret fields must be `#[serde(skip)]` or the struct doesn't compile (`DOCS/authentication.md:38-65`). The login field is `email` by default, or a field marked `#[auth(username)]` (`DOCS/authentication.md:67`). Set the table with `#[model(table = "adminusers")]` (`DOCS/models.md:117-127`). `Authorizable` (`can`/`authorize`) is implemented for every `Authenticatable` (`DOCS/authorization.md:306-308`). The model does not need to be registered as a guard.

```rust
// src/models/admin_user.rs (sketch, not compiled)
#[model(table = "adminusers")]
#[derive(Authenticatable)]
pub struct AdminUser {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub is_active: bool,
    pub locale: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

## 3. The admin "session guard" as a `RequestGuard`

`RequestGuard` is a container service with `async fn user(&self, &Request) -> Result<Option<Self::User>>` (`HTTP/auth/mod.rs:438-500`, `DOCS/authentication.md:474-527`). Nothing requires it to be stateless: on `web` routes, `request.session()` is available (`DOCS/session.md:140`). `Authenticate::via::<G>()` resolves the guard, calls `user`, and stores the result as `RequestUser<G::User>`. That makes `Auth<AdminUser>` and `Authenticated<AdminUser>` resolve to it, with no session guard involved (`HTTP/auth/middleware.rs:143-161`, `HTTP/auth/guard.rs:338-372`).

```rust
// src/http/guards.rs (sketch, not compiled)
pub const ADMIN_ID_KEY: &str = "_auth.admin.id";

#[singleton]
pub struct AdminSession;

impl RequestGuard for AdminSession {
    type User = AdminUser;

    async fn user(&self, request: &Request) -> laravel::Result<Option<AdminUser>> {
        let Ok(session) = request.session() else { return Ok(None) };
        let Some(id) = session.get::<i64>(ADMIN_ID_KEY) else { return Ok(None) };

        Ok(AdminUser::find(id).await?.filter(|admin| admin.is_active))
    }
}
```

The `is_active` filter does what the PHP `eloquent-active` provider does: a deactivated admin is logged out on their next request.

### Middleware and extractors for admin routes

- `Authenticate::via::<AdminSession>()` on the admin group (`DOCS/authentication.md:507-517`, `DOCS/routing.md:374-408`).
- In handlers, use `Authenticated<AdminUser>` (logged-in admin required) or `Auth<AdminUser>`. Both resolve from the request guard's user.
- **Guest redirect problem.** When `AuthenticateVia` rejects a guest, it returns the generic `unauthenticated()` error, and that error redirects to the single `#[auth::page(login)]`, which is the *front-end* login (`HTTP/auth/middleware.rs:43-84`). To send admin guests to the admin login, put your own `#[middleware]` in front of `via`. That middleware takes `Inject<AdminSession>` (`DOCS/middleware.md:57-80`, `DOCS/container.md:22`), calls `user(&request)`, and redirects to `admin::sessions::create` when it gets `None`. The `#[middleware]` + `Redirect` pattern is in `DOCS/middleware.md:34-55`. Because `via` skips its lookup when a `RequestUser` already exists, you will run the query twice unless you accept that. A cheaper option is to check only that `ADMIN_ID_KEY` is present in the middleware and let `via` do the lookup.
- To keep already-logged-in admins off the admin login page, write a small custom middleware that replaces `RedirectIfAuthenticated` (the built-in one only looks at the session guard).
- **Inertia shared props.** `request.user::<AdminUser>()` fails with the "no session guard" error on routes **without** `via::<AdminSession>` (`HTTP/auth/request.rs:27-29`). So in `HandleInertiaRequests::share`, only ask for `AdminUser` on admin routes, for example by checking that the path starts with the admin prefix, or share it from a separate admin middleware.
- `#[validate(authenticated)]`, the `current_password` rule and `Throttle` keys all work with a request-guard user, because they use `ErasedRequestUser` (`HTTP/auth/mod.rs:640-673`, `HTTP/auth/guard.rs:101-121`).
- In tests, `acting_as(&admin)` inserts a `RequestUser<AdminUser>` directly and `via` doesn't run its guard (`APP/testing/request.rs:384-387`, `DOCS/authentication.md:552`). A login test can post the credentials and then assert `session` contents, or follow up with `with_cookies_from`.

## 4. Login and logout under the Admin Path

### The configurable prefix

```rust
// src/config/admin.rs (sketch)
#[derive(Clone, Section)]
pub struct Admin {
    #[env("ERACMS_ADMIN_PATH", default = "admin-era")]
    pub path: String,
}

// src/app.rs
.with_routing(|routing, config| {
    let admin_path = format!("/{}", config.section::<Admin>().path);
    routing
        .web(routes::web::routes)
        .web(move |route| routes::admin::routes(route, &admin_path))
        // ...
})
```

Sources: `with_routing(impl FnOnce(&mut Routing, &Config))` receives the *final* configuration (`APP/foundation/mod.rs:603-609`). `Config::section::<T>()` is at `CORE/config/mod.rs:414`. `Routing::web(impl FnOnce(&mut Router) + 'static)` can be called more than once, because it pushes route files (`HTTP/routing/files.rs:26-29`). `Router::prefix(&str)` is at `HTTP/routing/router.rs:309`. Section syntax is in `DOCS/configuration.md:165-230`. Laravel builds links from the route handler (`route_to(handler, ..)`), so `redirect!(admin::dashboard::show)` follows the prefix automatically (`DOCS/routing.md:322-357`).

```rust
// src/routes/admin.rs (sketch)
pub fn routes(route: &mut Router, path: &str) {
    route.prefix(path).group(|route| {
        route.get("/login", admin::sessions::create);
        route.post("/login", admin::sessions::store);

        route
            .middleware((redirect_admin_guests, Authenticate::via::<AdminSession>()))
            .group(|route| {
                route.post("/logout", admin::sessions::destroy);
                route.get("/", admin::dashboard::show);
            });
    });
}
```

### Login handler (store)

`Auth::attempt` isn't available for `AdminUser`, so the handler does the same steps itself:

1. Declare the form field as `laravel::hash::Password`, not `String`. That type redacts the value in debug output and enforces the 72-byte limit (`DOCS/hashing.md:64-69`).
2. Find the admin with `AdminUser::first_where(AdminUser::email.eq(..))` (`DOCS/models.md:446-449`). Lowercase the email with `#[transform(lowercase)]` (`DOCS/authentication.md:255`).
3. Check the password with `hash::check(&form.password, &admin.password).await` (`DOCS/hashing.md:92-105`). The framework's `check_login`, which also equalizes timing when the account doesn't exist, is **not** re-exported (`APP/hash.rs` only exports `make`, `check`, `needs_rehash`; `CORE/hash/mod.rs:131`). To avoid leaking which emails exist through response time, run `hash::check` against a fixed dummy `$2y$` hash when no admin is found.
4. If `hash::needs_rehash(&admin.password)`, run `hash::make` and store the result (`DOCS/hashing.md:107-125`).
5. On failure, return `invalid!(email => "These credentials do not match our records.")` (`DOCS/authentication.md:264-283`). Throttle as in `DOCS/authentication.md:171-198` (`rate_limit::check/hit/clear`).
6. On success, call `session.regenerate()?` to prevent session fixation (`DOCS/session.md:248-254`). Then `session.put(ADMIN_ID_KEY, admin.id)` and redirect to the admin dashboard.

### Logout handler (destroy)

- If the front-end user and the admin may be logged in at the same time in one browser, call `session.forget(ADMIN_ID_KEY)` (`DOCS/session.md:237-242`) followed by `session.regenerate()?`.
- Otherwise call `session.invalidate()?`. It clears everything and issues a new id and CSRF token (`DOCS/session.md:256-262`).
- Then `inertia.clear_history()` (`DOCS/authentication.md:393-412`).
- Use a server-side session driver (database or redis) so a logout really revokes the session (`DOCS/session.md:262`).

### Password changes and resets for admins

There is no built-in support for these. To change a password, update the `PasswordHash` column with `update!`, which hashes plain passwords automatically (`DOCS/hashing.md:16,62`). The session-fingerprint logout of other devices only applies to the session guard. For a reset flow, build your own signed link or token, since `Passwords<AdminUser>` needs a session guard.

## 5. Password hashing

- Use `laravel::hash::{make, check, needs_rehash, Password, PasswordHash}` (`APP/hash.rs`). The algorithm is bcrypt with cost `BCRYPT_ROUNDS` (default 12), and the hashing runs on Tokio's blocking pool (`DOCS/hashing.md:18-27`).
- `make` writes `$2y$` hashes. `check` accepts `$2y$`, `$2b$` and `$2a$`, and rejects empty or malformed hashes (`CORE/hash/mod.rs:38-100,157-159`). The bcrypt hashes produced by eraCmsPhp (`bcrypt()` in `AdminUser::setPasswordAttribute`) therefore verify as they are.
- `create!` and `update!` hash plain strings assigned to `PasswordHash` columns (`DOCS/hashing.md:16,62`).
- `PasswordHash` doesn't implement `Serialize`, so the field must be `#[serde(skip)]` (`DOCS/hashing.md:71-90`).

## 6. A `#[policy]` gated on `su`

Rules from `DOCS/authorization.md`:

- Put `#[policy]` on an `impl` block of a unit struct. Every function in that block is an ability, so helper functions go in a separate `impl` block (lines 32-102).
- An ability returns `bool` or `Access` (`Access::deny(..)`, `deny_as_not_found()`) (lines 104-143).
- Abilities without a record take only the user (lines 145-176).
- `before(user) -> Option<bool>` runs first. `Some(true)` allows, `Some(false)` denies, and `None` falls through. It can also take `ability: &str` (lines 194-233).
- Methods can be `async` and return `laravel::Result<..>`. An error becomes a 500, not a denial (lines 235-263).
- Check with `admin.authorize(Policy::ability, args).await?`, `admin.can(..)`, `auth.authorize(..)` or `request.authorize(..)` (lines 265-338). Repo convention: keep the policy in the model file, after the model and before the factory (`.agents/skills/auth-and-authorization/SKILL.md`).

If `su` is a boolean column (or a computed field):

```rust
pub struct AdminPolicy;

#[policy]
impl AdminPolicy {
    fn before(admin: &AdminUser) -> Option<bool> {
        admin.su.then_some(true)
    }

    pub fn manage_admins(_admin: &AdminUser) -> bool {
        false
    }
}
```

If `su` stays a role, as in eraCmsPhp's `adminuser_role`, note that **`before` cannot be `async`**. The macro rejects it with *"`before` must be a plain function that isn't async or generic"* (`laravel-rust-http-macros-0.2.0/src/policy.rs:82-91`). There are two options:

- Load the role when the admin is resolved, inside `AdminSession::user`, into a non-column field (or a `su: bool` read from a join or view). Then `before` stays synchronous, as above.
- Or make each ability `async fn ...(admin: &AdminUser) -> laravel::Result<bool>` and query the pivot there (`DOCS/authorization.md:235-263`). Put the shared role query in a separate `impl AdminPolicy` block without `#[policy]`.

Usage in a handler: `admin.authorize(AdminPolicy::manage_admins, ()).await?;` with `admin: Authenticated<AdminUser>`.

## Recommendation

- If `adminusers` must stay a separate table (parity with the PHP data): use **option C**. Keep the one session guard on `User`, add an `AdminSession` `RequestGuard` keyed on `_auth.admin.id`, add a custom guest-redirect middleware plus `Authenticate::via::<AdminSession>()` on a group prefixed from an `Admin` config section, write login and logout by hand with `hash::check` and `session.regenerate` / `forget` / `invalidate`, and add `AdminPolicy` with a synchronous `before` for `su`. Accept that admins get no remember-me and no built-in reset.
- If keeping the table separate is not a hard requirement, **option B** (admins as `User` with a role or flag) is what the framework is designed for, and it saves all the hand-written auth code.
