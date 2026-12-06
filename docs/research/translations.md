# laravel-rust 0.2: models with a `*_translations` table

Research for [issue #3](https://github.com/marcoax/eraCmsRust/issues/3).

**Question.** How do you model `articles` + `article_translations` (unique `(article_id, locale)`) in the installed laravel-rust, covering the relationship, loading "an Article with its `it` translation" without N+1, filtering and sorting lists by translated columns, forward-only PostgreSQL migrations, and a factory that creates the entity with its translations?

**Version.** `laravel-rust = 0.2.0` (all `laravel-rust-*` crates are 0.2.0, see `Cargo.lock`).

**Sources.** Only the docs bundled with the crate and the crate source:

- Docs: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-0.2.0/docs/` (called `docs/` below)
- Source: `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/laravel-rust-database-0.2.0/src/` (called `db-src/`) and `laravel-rust-model-macros-0.2.0/src/` (called `macros-src/`)
- Reference schema: `~/web/eraCms/eraCmsPhp/db/era_install.sql` (`CREATE TABLE articles`, `CREATE TABLE article_translations`)

## TL;DR

- The framework has **no built-in translatable concept**: no trait like PHP's `Translatable`, no automatic attribute fallback, and no current-locale scope. You model it as an ordinary one-to-many relationship.
- Declare `#[has_many] translations: HasMany<ArticleTranslation>` on `Article`, plus `#[has_one] translation: HasOne<Option<ArticleTranslation>>`. Load the single-locale relation with a **constrained eager load** (`Article::translation.query(|q| q.filter(ArticleTranslation::locale.eq(locale)))`). That costs one query for the articles and one for all their translations, so no N+1.
- Filter list queries with `has_where(Article::translations, …)`. Sort them with a `join` on `article_translations` (model queries select `articles.*` qualified, so joined columns don't clobber `id`), or with a correlated `select_column` subquery in `order_by`.
- Migrations: `table.foreign_id("article_id").constrained().cascade_on_delete()` plus `table.unique(["article_id", "locale"])`.
- Factory: `ArticleTranslationFactory` with `article: Article::factory()`, plus a state on `ArticleFactory` that calls `self.has(Article::translations, ArticleTranslation::factory().count(n).sequence(...))`.
- Main limitation: a relationship `filter` is a static attribute expression, so you can't write a "current locale" relationship. The cleanest workaround is a constrained eager load wrapped in a helper on `Article`.

## 1. Models and relationships

Conventions that apply here:

- The table name is the snake_case plural of the struct, so `ArticleTranslation` becomes `article_translations` (`docs/models.md:111-125`).
- The foreign key of `#[has_many]` / `#[has_one]` defaults to the parent's snake_case name + `_id`, here `article_id` (`docs/model-relationships.md:94-131`).
- Nullable columns are `Option<T>`. `#[default]` marks columns that have a DB default (`docs/models.md:152-160`).
- `foreign_id`/`id` map to `i64` or another integer type (`docs/schema.md:162-181`). This app's `User` uses `u64` (`src/models/user.rs:9`), so match that. Column-to-column comparisons need the same Rust type on both sides (`docs/models.md:515`).
- Keep the model, then the policy, then the factory in one file, and re-export from `src/models/mod.rs` (`docs/factories.md:92-108`, repo skill `database-and-models`).

```rust
// src/models/article.rs
use laravel::model::{BelongsTo, HasMany, HasOne, model};
use laravel::time::Timestamp;

#[model]
pub struct Article {
    pub id: u64,
    pub domain: String,
    pub parent_id: Option<u64>,
    pub sort: Option<i32>,
    #[default]
    pub is_active: bool,
    // ...non-translated columns (image, banner, link, template_id, ...)
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub translations: HasMany<ArticleTranslation>,
    /// Exactly one locale, picked at load time with `.query(..)`. See §2.
    #[has_one]
    pub translation: HasOne<Option<ArticleTranslation>>,
}

#[model]
pub struct ArticleTranslation {
    pub id: u64,
    pub article_id: u64,
    pub locale: String,
    pub slug: Option<String>,
    pub menu_title: Option<String>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub intro: Option<String>,
    pub description: Option<String>,
    pub r#abstract: Option<String>, // or rename the field + #[column("abstract")]
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub seo_no_index: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub article: BelongsTo<Article>,
}
```

Notes:

- `abstract` is a reserved Rust keyword. Either use a raw identifier or name the field something else and map it with `#[column("abstract")]` (`docs/models.md:127-138`). This is untested; prefer the `#[column]` rename.
- `HasOne<Option<T>>` is required when a row may be missing. Loading a non-optional `HasOne<T>` with no row returns an error (`docs/model-relationships.md:119-124`, `db-src/model/loaded.rs:577-588`).
- **`HasOne` keeps the first row of the related query** (`db-src/model/loaded.rs:605-611`: `related.into_iter().next()`), and rows are filled "in the query's order" (`db-src/model/loaded.rs:30-31`). So a plain `#[has_one]` over a one-to-many table is safe as long as the load narrows or orders the rows. That's the key to §2.
- Relationships are never lazy-loaded. Reading an unloaded one panics with ``Article::translation isn't loaded; add `.with(...)` `` (`docs/model-relationships.md:86`, `:836-870`). Use `is_loaded()` / `try_loaded()` when unsure.

## 2. Loading "Article with its `it` translation" (no N+1)

A constrained eager load runs one extra query for all parents (`docs/model-relationships.md:598-620`, `:636-677`; `Relation::query` in `db-src/model/relation.rs:140-153`):

```rust
let article = Article::query()
    .with(Article::translation.query(|q| q.filter(ArticleTranslation::locale.eq("it"))))
    .find_or_fail(id)
    .await?;

let title = article.translation.as_ref().and_then(|t| t.title.as_deref());
```

The same works for lists (`.get()`, `.paginate(n)`) and on models you already hold (`article.load(...)` / `articles.load(...)`, `docs/model-relationships.md:755-807`).

**With a locale fallback** (e.g. `it`, then `en`), there's still one query. Load both locales ordered by preference, and `HasOne` keeps the first row (`in_order_of`: `docs/models.md:739-751`; first-row fill: `db-src/model/loaded.rs:605-611`):

```rust
let locales = [locale, fallback];
let articles = Article::query()
    .with(Article::translation.query(move |q| {
        q.filter(ArticleTranslation::locale.is_in(locales))
            .in_order_of(ArticleTranslation::locale, locales)
    }))
    .order_by(Article::sort)
    .get()
    .await?;
```

To reuse this, wrap it in a function that takes and returns `Builder<Article>` (see "Recommended pattern" below) rather than returning the eager spec itself. The docs only show `.with(...)` inline and don't name a public trait for "something `with` accepts".

To load **all** translations (e.g. for the admin edit form), use `.with(Article::translations)`.

## 3. Filtering and sorting lists by translated columns

**Filter.** Use `has_where` / `exists_where` on the relationship. These compile to a correlated `exists` (`docs/model-relationships.md:494-547`):

```rust
let found = Article::query()
    .has_where(
        Article::translations,
        ArticleTranslation::locale.eq(locale) & ArticleTranslation::title.contains(&term),
    )
    .with(Article::translation.query(move |q| q.filter(ArticleTranslation::locale.eq(locale))))
    .paginate(20)
    .await?;
```

**Sort, option A: join.** Model queries support `join`/`left_join` with typed-column conditions (`docs/models.md:582`, `docs/queries.md:636-669`). Typed columns render table-qualified (`db-src/model/column.rs:252-254`). The model query always selects `"articles".*` qualified, "because a joined table's columns would replace the model's columns of the same names, such as `id`" (`db-src/model/query.rs:507-515`). The unique `(article_id, locale)` key makes the join 1:1, so pagination stays correct:

```rust
let articles = Article::query()
    .left_join(
        "article_translations",
        ArticleTranslation::article_id.eq(Article::id) & ArticleTranslation::locale.eq(locale),
    )
    .order_by(ArticleTranslation::title)
    .order_by(Article::id)          // deterministic tie-breaker for pagination
    .with(Article::translation.query(move |q| q.filter(ArticleTranslation::locale.eq(locale))))
    .paginate(20)
    .await?;
```

**Sort, option B: correlated subquery, no join.** `select_column` turns a model query into a single-column subquery (`docs/models.md:576-600`, `db-src/model/query.rs:488-490`), and `order_by(subquery.asc()/desc())` is supported (`docs/queries.md:393-402`, `db-src/db/builder.rs:434-452`):

```rust
let title_it = ArticleTranslation::query()
    .filter(ArticleTranslation::article_id.eq(Article::id) & ArticleTranslation::locale.eq(locale))
    .select_column(ArticleTranslation::title);

let articles = Article::query().order_by(title_it.asc()).order_by(Article::id).get().await?;
```

Option A is simpler and lets the same join also serve filters (`.filter(ArticleTranslation::title.contains(..))`). Use B when you only need ordering and want to avoid join semantics.

**Flat projections.** Model queries have no `select`/`add_select`, so you can't hydrate `title` onto `Article` itself (`docs/model-relationships.md:752`, `db-src/db/builder.rs:325-328`). For lightweight list/API rows (id + translated title + slug), query `db::table("articles").join(...).select([...])` into a `#[derive(db::FromRow, Serialize)]` struct (`docs/queries.md:40-72`, `:636-669`).

## 4. Writing translations

- Create with the parent: `create!(article.translations() { locale: "it", title: .. })` fills `article_id` automatically (`docs/model-relationships.md:872-893`). A nested create also works: `create!(Article { domain: .., translations: [ArticleTranslation { locale: "it", .. }] })` runs as one transaction (`docs/models.md:1026-1053`; has-many list syntax shown at `docs/model-relationships.md:1631-1637`).
- Upsert one locale on save: `ArticleTranslation::upsert(rows, (ArticleTranslation::article_id, ArticleTranslation::locale), [..columns..])`. Use a tuple because the key columns have mixed types (`u64`, `String`). On PostgreSQL this needs the unique index from §5 (`docs/models.md:1165-1189`). `upsert` doesn't run hooks/events (`docs/models.md:1189`). Alternatively use `ArticleTranslation::update_or_create(ArticleTranslation::article_id.eq(id) & ArticleTranslation::locale.eq("it"), create!(...))` (`docs/models.md:1099-1107`).

## 5. Migrations (PostgreSQL, forward-only)

Migrations are Rust files in `database/migrations/`, one `pub async fn migrate(tx: &mut AnyTransaction<'_>)`. They run inside a transaction on PostgreSQL, so a failure rolls back cleanly. There's no `down`; you fix things with a new forward migration (`docs/migrations.md:43-71`, `:93-114`). The directory is auto-registered via `laravel::db::migrations!` in `src/app.rs` (`docs/migrations.md:243-262`). Generate them with `laravel make:migration create_articles_table` (`docs/migrations.md:30-41`).

```rust
// database/migrations/2026_12_06_000000_create_articles_table.rs
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.string("domain");
            table.foreign_id("parent_id").nullable().references("articles").null_on_delete();
            table.integer("sort").nullable();
            table.boolean("is_active").default(true);
            // ...remaining non-translated columns
            table.timestamps();
        })
        .await
}
```

```rust
// database/migrations/2026_12_06_000001_create_article_translations_table.rs
use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("article_translations", |table| {
            table.id();
            table.foreign_id("article_id").constrained().cascade_on_delete();
            table.string("locale").length(10);
            table.string("slug").nullable();
            table.string("title").nullable();
            table.text("description").nullable();
            table.text("abstract").nullable();
            // ...menu_title, subtitle, intro, seo_* as nullable strings
            table.timestamps();

            table.unique(["article_id", "locale"]);   // article_translations_article_id_locale_unique
            table.index(["locale"]);
        })
        .await
}
```

Sources:

- `constrained()` infers `articles` from `article_id`, and `references("articles")` names the table explicitly (`docs/schema.md:370-391`).
- The FK actions (`cascade_on_delete`, `null_on_delete`, ...) are listed at `docs/schema.md:393-400`.
- Composite `unique([...])`/`index([...])` and the `{table}_{columns}_{kind}` naming are at `docs/schema.md:312-336`. The generated name matches the PHP schema's `article_translations_article_id_locale_unique`.
- Column modifiers and `.default(..)` are at `docs/schema.md:184-246`.
- `timestamps()` creates nullable columns, hence `Option<Timestamp>` (`docs/schema.md:150`, `docs/models.md:203-208`).

Chain `.nullable()` *before* `references`/`constrained` (`docs/schema.md:385`). The PHP `articles.parent_id` has no FK. Adding a self-FK as above is optional. Since PostgreSQL DDL is transactional, both tables can live in one migration if preferred (`docs/migrations.md:65-69`). Two files keep each table change separate.

## 6. Factories

A factory is a `#[factory(Model)]` unit struct with a `definition` returning `create!(..)`. A `#[belongs_to]` parent can be another factory, and it's skipped when the row is created via a parent's `has` (`docs/factories.md:44-137`). States are methods returning `Self` (`docs/factories.md:139-177`). `has` creates children through `#[has_many]` / `#[has_one]` in the same transaction and hydrates the relation (`docs/factories.md:268-306`). `count(n)` returns `Many<M>`, which supports `sequence(|create, fake, index| ..)` (`docs/factories.md:194`, `:250-263`; `db-src/model/factory.rs:288-297`). The generated `ArticleFactory` wrapper exposes `has` returning `Self`, so it can be used inside a custom state (`macros-src/factory.rs:57-68`).

```rust
// src/models/article.rs (below the models)
use laravel::model::{Faker, IntoCreate, create, factory};

const LOCALES: [&str; 2] = ["it", "en"];

#[factory(Article)]
pub struct ArticleFactory;

impl ArticleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Article> {
        create!(Article { domain: "page" /* ...required columns */ })
    }

    pub fn translated(self) -> Self {
        self.has(
            Article::translations,
            ArticleTranslation::factory()
                .count(LOCALES.len())
                .sequence(|t, _, index| t.locale(LOCALES[index % LOCALES.len()])),
        )
    }
}

#[factory(ArticleTranslation)]
pub struct ArticleTranslationFactory;

impl ArticleTranslationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ArticleTranslation> {
        create!(ArticleTranslation {
            article: Article::factory(),
            locale: "it",
            title: fake.sentence(),
            slug: fake.slug(), // verify Faker method names in docs/factories.md#fake-data
        })
    }
}

// Usage
let article = Article::factory().translated().create().await?;        // 1 article + it/en
let one = Article::factory()
    .has(Article::translation, ArticleTranslation::factory())          // single `it` row via #[has_one]
    .create()
    .await?;
```

Caveats:

- `has` through a `#[has_one]` accepts one factory only. Passing `count(..)` panics (`db-src/model/factory.rs:1066-1071`, `docs/factories.md:298-306`).
- Call custom states (`translated()`) before `count(..)` (`docs/factories.md:194`).
- I didn't verify whether the `sequence` index restarts per parent or runs across all children of a multi-parent create. Using `index % LOCALES.len()` stays correct either way, and the unique index catches any mistake.
- For a single translation with custom values, `after_creating` is also available (`docs/factories.md:435-461`).

## Limitations and the cleanest workaround

| Limitation | Source | Workaround |
| --- | --- | --- |
| No translatable abstraction (no auto attribute proxy, fallback, or locale scope) | Absent from `docs/` (no hits for "locale"/"translat" in models, relationships, or queries docs) | Plain `has_many` + `has_one` and the helpers below |
| Relationship `filter = ...` is a compile-time attribute expression (typed columns or a no-arg scope), so it can't bind the request's locale | `docs/model-relationships.md:357-391` | A constrained eager load `.query(..)` at load time. For a small fixed locale set you *could* declare `#[has_one(filter = ArticleTranslation::locale.eq("it"))] translation_it`, but that doesn't scale |
| Model queries can't add selected columns, so translated fields can't be flattened onto `Article` | `docs/model-relationships.md:752`; `db-src/db/builder.rs:325-328` | Read via `article.translation`, or use `db::table(...).join(...).select(...)` into a `FromRow` DTO for flat lists |
| Unloaded relation access panics | `docs/model-relationships.md:850-870` | Always load through one helper/scope, and use `try_loaded()` in shared serializers |
| `upsert` skips hooks/events | `docs/models.md:1189` | Use `update_or_create` if hooks matter |

**Recommended pattern.** One `Article` scope like `pub fn localized(query: Builder<Article>, locale: &'static str /* or owned String */) -> Builder<Article>` can't be passed to `.scope(..)` directly because of the extra argument (`docs/models.md:661-675` shows `fn(Builder<Self>) -> Builder<Self>`). Write a plain associated function that takes the builder and the locale and returns the builder: it adds `.with(Article::translation.query(locale filter + fallback ordering))`, and optionally the `left_join` for sorting. Every list and detail handler calls `Article::localized(Article::query(), &locale)`. That puts the "current locale" policy in one place and avoids N+1 by construction.

## Not verified

- I compiled none of the snippets. Exact names to check while implementing: the `Faker` methods (`docs/factories.md:482-533`), the `abstract` field mapping, and whether `in_order_of` inside a `.query(..)` closure keeps its order through the eager loader (the source says rows fill "in the query's order", `db-src/model/loaded.rs:30-31`).
- `paginate` combined with `left_join` was inferred from the qualified `articles.*` select and isn't explicitly documented.
