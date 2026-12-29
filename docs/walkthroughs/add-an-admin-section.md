# Walkthrough: add an Admin Section with the skill

This page follows a real run of the `eracms-rust-admin-module` skill in Claude Code, from the request to the finished section. The example is an **Events** section, an entity that eraCms PHP does not have.

**[Watch the video](https://www.youtube.com/watch?v=Abw3Ey-X9hI)** (1:40, no audio): the same example, with the code and the plan abridged and the waiting times cut.

It is a snapshot of December 26, 2026, built on commit [`05d7d30`](https://github.com/marcoax/eraCmsRust/commit/05d7d30777ae8685195368aa78ae31e5cff457e4), and is not kept in sync with the code. The Events code is not part of this repository. For the current rules, read [Extending Admin Sections](../agents/admin-sections.md).

## 1. The request

```text
/eracms-rust-admin-module Add an Event section to the Cms menu, for the events we organise.

- title: required, translated
- description: optional rich text, translated
- event date: required
- venue: optional, one line of text
- image: optional
- published: off by default

List: image, title, event date, venue, published; newest event first.
Filters: title, event date range, published.
Edit inline: published only.
Events have no page on the website.
```

List the fields and say which are required or translated, then describe the list, its filters and what can be edited inline. Whatever you leave out comes from eraCms PHP or from the defaults of the skill.

## 2. What the skill asked

**Who can use the section?** The request does not say, and the skill always asks for an entity that PHP does not have. The answer was `su` and `admin`, so the `user` role is refused.

Everything else came from the request or the defaults:

| Decision | Value | Source |
| --- | --- | --- |
| Actions | create, edit, delete, bulk delete | default |
| Timestamps | `created_at` and `updated_at`, `NOT NULL` | default |
| Order | event date, latest first | request |
| Slug, SEO texts | none | request: no page on the website |
| Sort position | none | not requested |

## 3. A missing capability stops the run

The first run stopped before writing any code. Every date in the existing sections was optional: the date range filter did not accept a `NOT NULL` column, and no shared function read a required date on save.

The skill does not work around such a gap inside the new section. It reports what is missing with a draft issue, and the maintainer chooses. Here the shared code was extended first ([#411](https://github.com/marcoax/eraCmsRust/issues/411), [#412](https://github.com/marcoax/eraCmsRust/pull/412)), then the run started again from the request.

## 4. The plan

The skill writes the plan in a file outside the repository and waits for approval. An excerpt:

```text
Key `events`, title "Events". List: image, title, event_date, venue, is_active (inline). Order event_date desc.
Filters: title (text), from_date/to_date (OpenEnded range), is_active (active_status).
Form: title Input required; event_date Date required; venue Input max 255; description RichText; image upload;
is_active Checkbox default false.

Follow: src/models/hp_slider/ (translated rich text without slug/SEO, image, active filter: whole model),
src/models/news/list.rs (date column, title filter), src/models/example/list.rs (OpenEnded range),
src/models/setting/ (venue)

Unsupported: None.
```

"Published" became the shared `is_active` column, which the English admin labels "Active".

After approval, the section was built in a new session that started from the plan file, as the skill recommends.

## 5. The code

The new files are the migration, the tests and one folder for the model, split as [Model layout](../agents/model-layout.md) requires:

```text
database/migrations/2026_12_26_210820_create_events_table.rs
src/models/event/
    mod.rs  builder.rs  factory.rs  fields.rs  form.rs  input.rs  list.rs
tests/admin/events.rs (registered in tests/admin/mod.rs)
```

`fields.rs` declares each form field and its rules once:

```rust
pub(super) fn field_spec() -> FieldSpec {
    FieldSpec::translated(Event::SECTION, Event::TRANSLATED_ATTRIBUTES)
        .add(Field::required_text("title", TITLE))
        .add(Field::required_date("event_date", "list.eventDateRequired"))
        .add(Field::text("venue", VENUE))
        .add(Field::textarea("description", TextField { max_length: None }).kind(|| FieldKind::RichText))
        .add(Field::image("image_media_id").label("field.image"))
        .add(Field::checkbox("is_active", false))
}
```

[Admin fields](../admin-fields.md) lists every field type.

`list.rs` declares the filters and the columns, abridged here. Only `is_active` is writable:

```rust
list_filters!(
    #[laravel::query]
    Event,
    EventFilters,
    #[validate(max_length(255))]
    title: String => Filter::text("column.title", |query, title| {
        query.filter(EventTranslation::title.contains(title))
    }),
    dates(from_date, to_date): Date => DateFilter::new(Event::event_date, DateMode::OpenEnded),
    #[validate(max_value(1))]
    is_active: u8 => Filter::active_status("column.isActive"),
);

list_columns!(
    Event,
    Column::new("image", "column.image", ColumnKind::Image).read_only(),
    Column::new("title", "column.title", ColumnKind::Text)
        .orderable(|direction| direction.of(EventTranslation::title))
        .read_only(),
    // event_date and venue follow the same pattern
    is_active_column!(Event).writable(&cell_writer!(Event, is_active, BooleanField)),
);
```

One entry in `src/config/admin_list.rs`, added to `SECTIONS`, registers the section:

```rust
pub const EVENTS: ListSection = ListSection {
    routes: SectionRoutes::with_form::<Event>(),
    menu: SectionMenu {
        home: true,
        ..SectionMenu::new("section.events", "fas fa-calendar-alt", CMS_GROUP)
    },
    columns: Event::COLUMNS,
    search: Event::FILTERS,
    actions: Actions::DEFAULT,
    default_order: &[("event_date", Direction::Desc)],
    page_sizes: PAGE_SIZES,
    default_page_size: DEFAULT_PAGE_SIZE,
    roles: &["su", "admin"],
};
```

The other changes were the Pages submenu, the export in `src/models/mod.rs`, the English and Italian labels, the architecture documents and the existing tests that list every section. The route files, the shared form and list code and the React files did not change.

## 6. The result

The list, filtered by a date range:

![Events list with two events between June 1 and September 30, 2027](images/events-list.webp)

A form submitted without the title and the date is refused, and keeps what was typed:

![New event form with the errors "The title field is required." and "The event date field is required."](images/events-form-refused.webp)

A saved event, with one panel for each language:

![Edit form of the event "Autumn Book Fair"](images/events-form-edit.webp)

## 7. The checks and the report

The skill checks roles, values, routes, schema, labels and duplicated code, runs the whole test suite and tries the section in the browser. The final report, abridged:

```text
Status: ready_for_review

The whole Rust suite (1004), the frontend tests (178) and every pre-commit check pass.
Approved departures: none. Unsupported options: none.
Duplication: repeated per-section form code. Waiting for the maintainer's choice.
```

The report also says what a reviewer should know:

- **Browser review:** after the login, mouse and keyboard events stopped reaching the page, so a script operated the buttons and fields. The report asks for a person to click through the section once.
- **Duplication:** the form repeats save code that other sections already have. It became a separate issue, [#413](https://github.com/marcoax/eraCmsRust/issues/413).
- **Development database:** the migration ran only on a disposable database. The dashboard fails on any other database until the migration runs there.

The skill commits, pushes or opens a pull request only when you authorize it.
