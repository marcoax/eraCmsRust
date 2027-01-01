# Admin Section lists

Part of [Extending Admin Sections](admin-sections.md), which holds the rules for every change.

## Write only what differs from the trait defaults

`AdminSection` and `AdminList` supply these methods. Leave them out unless the section matches the last column.

| Method | Default | Write it when |
| --- | --- | --- |
| `AdminSection::TRANSLATION` | `None` | The title is translated: `Some(Translated::RECORD)`, as `src/models/faq/list.rs`. It supplies `find_with_title`, `title` and `list_query` |
| `AdminSection::find_with_title` | Finds the record by id, with the Primary Locale translation when `TRANSLATION` is declared | `title()` reads something else that must be loaded |
| `AdminSection::title` | The Primary Locale title of `TRANSLATION` | The title is not translated |
| `AdminList::list_query` | `join_translation()` of `TRANSLATION` | The section is not translated, keeps untitled records (Tag) or loads more relations (Article, News) |
| `AdminSection::delete_record` | Deletes the record | Deletion has its own guard or transaction, as Admin User, which checks the actor it receives again once it holds the lock |
| `AdminList::THUMBNAIL` | The only column of `ATTACHED_MEDIA` | The list shows an image and the section has several media: name the image column, as `src/models/news/list.rs` does |
| `AdminList::selected` | The selected records still there | They must be deleted in a given order, as Article |

Without `TRANSLATION`, a missing `title` or `list_query` fails `cargo build`, though not `cargo check`, as a missing `THUMBNAIL` does.

`type Page` is what the cells of a page share, loaded once by its `ListPage::load`:

- `()` when each cell reads its own record.
- `Thumbnails` for the image column: nothing to load by hand, and the cell is `thumbnails.cell(self)`, as in `src/models/widget/list.rs`.
- The section's own type when the cells share more. Implement `ListPage` for it and load its images with `Thumbnails::load(records)`, as `ExamplesPage` does in `src/models/example/list.rs`.

## Query the Primary Locale translation

`translated_fields!` implements `HasTranslations`, which gives every query of the model the methods of `TranslationBuilder` (`src/models/builder.rs`). Those for the Primary Locale derive the table, key and locale: never write that join in a section.

| Method | Records without a primary translation | Use it for |
| --- | --- | --- |
| `with_translation()` | Fail to load, unless `translation` is an `Option` | Reading titles outside the section's own record, as filter options |
| `join_translation()` | Left out | A `list_query` whose filters or order read the texts: the default with `TRANSLATION` |
| `left_join_translation()` | Kept, provided the model declares `HasOne<Option<..>>` | The same, for a list that must show them, as Tag |

Both joins also load the relation. None filters by publication or by title.

Website queries name their locale instead: `has_translation(locale)` keeps the records with an Available Translation and loads nothing, `with_locale(locale)` loads `localized_translation` and keeps every record. The second needs that relation on the model and `localized:` in `translated_fields!`, as in Article and News.

Code that needs only the titles of a translated model, as options, suggestions or labels, uses the shared read, never `with(translation)` or a query of its own. It takes one query with an inner join on the Primary Locale translation, reads only the columns named, leaves out the records without it and orders by title, then `id`. Add filters and `limit` before the call.

```rust
Tag::query().titles().await?;                               // (id, title)
Category::query().titles_with(Category::parent_id).await?; // (id, title, parent_id)
Article::query().titles_with((Article::parent_id, Article::sort)).await?;
```

A list cell showing the title of a related record loads the relation instead, `with(Relation.with(X::translation))`: it reads only the rows of the page.

## Declare the filters

A model declares its filters once, with `list_filters!` in its `list.rs`, as `src/models/example/list.rs` does. The macro generates the typed query input (`ExampleFilters`, named in `type Filters`) and `Example::FILTERS`, in the order the search bar shows them. A section without filters sets `type Filters = NoFilters`.

```rust
list_filters!(
    #[laravel::query]
    Country,
    CountryFilters,
    name: String => Filter::text("column.name", |query, name| query.filter(Country::name.contains(name))),
);
```

Keep the `#[laravel::query]` line: the macro cannot write it itself. Each entry is `key: Type => Filter`, with any `#[validate]` above it. `dates(...)` declares a date range and takes no `#[validate]`. The key is the query string parameter. `Filter` has one constructor per kind, which requires its query operation and its options or lookup, so a missing binding or a wrong type does not compile: `text`, `number`, `active_status`, `relation`, `distinct` and `suggest`.

`dates(from_date, to_date): Date => DateFilter::new(Example::date, DateMode::OpenEnded)` declares both bounds of a date range, on a required or a nullable date column. With both bounds the interval is inclusive, with neither there is no constraint. With one bound, `OpenEnded` is an inclusive lower or upper limit and `SingleDay` matches that day. In the query string, and so in tests, the bounds are written `YYYY-MM-DD`, whatever format the filter's label shows: `?from_date=2026-05-02`.

Chain `.roles(&["su", "admin"])` on a `Filter` to restrict it; date bounds have no roles. `ListSection::search_for` applies it to the field drawn, the query and the suggestion URL: a hidden filter's value in the URL changes nothing. A key no filter declares is ignored. A filter in `SECTIONS` whose model differs from its section's fails to compile.

## Decided behaviour

These hold for every Admin Section that has the behaviour, unless its issue says otherwise. Change one only when an issue or the maintainer decides it.

- **Locale**: the list, its title filter and its inline title edit use the Primary Locale, whatever the Admin Locale ([#171](https://github.com/marcoax/eraCmsRust/issues/171)).
- **Sort parameters**: at most three distinct sort columns. An unknown column is ignored, and a missing or unknown direction is ascending ([#234](https://github.com/marcoax/eraCmsRust/issues/234)).
- **Missing values**: they sort below every other value, first ascending and last descending.
- **Inline edits**: only the declared editable columns are written, with the rules of the form and the column's role checks ([#146](https://github.com/marcoax/eraCmsRust/issues/146)). An inline edit cannot empty the position.
- **Download**: every record that matches the list's filters, in its order, without paging. Headings are written as declared, untranslated, and texts use the Primary Locale. A filter or sort closed to the role is ignored, as in the list ([#54](https://github.com/marcoax/eraCmsRust/issues/54)).
- **Single delete**: leads back to the previous page.
- **Bulk delete**: one request, one transaction per record. A record that cannot be deleted counts as not deleted while the others stay deleted, and the notice gives both counts. A selection holding every active superuser is partly deleted: the last one always stays (#234).
- **Failed requests**: an HTTP or network error shows an alert inside the list, with the rows kept. After a failed delete or inline edit the alert has a "Refresh list" action and the edited cell returns to its value. The action and the refresh are one Inertia visit, so the alert claims neither outcome (#234).
- **Page size on mobile**: always behind the Filters button. **Empty list**: `page` stays in the URL. **Record label**: blank when the title is blank ([#313](https://github.com/marcoax/eraCmsRust/issues/313)).
