# eraCms PHP parity

eraCmsRust ports eraCms PHP. Read this before any task that ports, matches or compares a behaviour or a screen of the PHP version.

## Where the PHP checkout is

The PHP checkout sits next to this repo, at `../eraCmsPhp` (`~/web/eraCms/eraCmsPhp` on the maintainer's machine). Treat it as read-only. Paths below are relative to it.

The running PHP app, for side-by-side comparison, is described in the `running-the-app` skill (`.agents/skills/running-the-app/SKILL.md`).

## Parity rules

1. **The admin UI copies PHP eraCms.** Layout, CSS classes, element order, labels and icons of the admin come from the PHP source: read the Blade, Vue and CSS, and the code that assembles them, before writing admin UI. Do not redesign or fill an unknown detail by guesswork. Where Rust cannot match (a field the model lacks, a Vue-only library), say so in the handoff instead of improvising.
2. **PHP is the tiebreaker for behaviour.** When a behaviour is in doubt, look up what PHP does and make that the default. A deliberate departure from PHP is allowed only when the issue or the maintainer states it. Port behaviour, not code: never translate the PHP implementation line by line.
3. **Admin lists come from one central configuration**, as PHP's `config/eraCms/admin/list.php` drives its generic list. A new Admin Section adds a configuration entry, not a bespoke list page.
4. **An admin form ports the model's PHP field spec.** Before writing or changing a `src/models/*/form.rs`, open the model's `getFieldSpec()` in `app/Models/` and compare it field by field: order, the `*Object` type behind each field (`app/eraCms/Tools/ValueObject/Form/`), `required`, `hidden`/`display`, and the rules in `addValidation()`. Where the spec says nothing, the defaults are in `app/eraCms/Admin/Decorators/DataTypeFactory.php`. Do not port `addId()`: PHP never draws its `IdObject` (`display = 0`), so a form never declares the primary key, neither in `form_fields` nor in `form_values`. Build the Rust form the way `src/models/example/form.rs` does, the reference for every Field Kind and the `Example::getFieldSpec()` port.

## Articles list

Sort is hidden in mobile cards in both sections (#113). The Articles list uses a native select for the Parent filter. Dummy item is opt-in with `ERACMS_PLACEHOLDER_CONTENT=true` on Pages.

## Where each area lives

| Area in this repo | eraCms PHP counterpart |
| --- | --- |
| Admin layout, navbar, sidebar, dashboard (`resources/js/layouts/`, `resources/js/components/admin/`, `resources/js/pages/Admin/Dashboard.tsx`) | `resources/views/admin/master.blade.php`, `resources/views/admin/home.blade.php`, `app/eraCms/Admin/NavBarComponent.php`, `app/eraCms/Admin/DashBoardComponent.php`, `resources/js/components/admin/AdminSidebar.vue`, `resources/js/components/admin/Dashboard/` |
| Admin lists (`src/config/admin_list.rs`, `src/admin_list/`, `src/http/handlers/admin/lists.rs`, `src/models/*/list.rs`, `resources/js/pages/Admin/List.tsx`) | `config/eraCms/admin/list.php`, `app/eraCms/Admin/AdminList.php`, `app/eraCms/Admin/AdminListData.php`, `resources/views/admin/list.blade.php`, `resources/js/components/admin/AdminList*.vue` |
| Dummy item (`src/models/article/placeholder_content.rs`, `resources/placeholder-content/`, `PlaceholderContentDialog.tsx`) | `app/eraCms/Domain/Admin/PlaceholderContent/`, `resources/placeholder-content/`, `resources/js/components/admin/AdminListPlaceholderContentDialog.vue` |
| Admin create and edit form (`src/admin_form/`, `src/models/*/form.rs`, `resources/js/pages/Admin/Edit.tsx`, `resources/js/components/admin/form/`) | `app/eraCms/Admin/AdminForm.php` (field and selector order in `initForm()`), `app/eraCms/Admin/AdminFormLanguageSection.php`, `app/eraCms/Admin/Decorators/AdminForm/`, each model's `$fieldspec` in `app/Models/`, `resources/views/admin/edit.blade.php`, `resources/views/admin/inputs/` |
| Admin create and edit operations: opening, store and update (`src/http/handlers/admin/sections.rs`) | `app/eraCms/Admin/Controllers/AdminPagesController.php`, `AdminSectionViewModel::edit`, `app/eraCms/Admin/Requests/AdminFormRequest.php`, `app/eraCms/Admin/AdminFormFieldsProcessor.php` and its processors (conversion, slugs, authorship, media, relations, translations, cache invalidation) |
| Admin inline edits (`src/http/handlers/admin/list_changes.rs`) | `app/eraCms/Admin/Requests/AdminListFieldRequest.php`, `app/eraCms/Admin/Controllers/AjaxController.php`; both requests use `BuildsFieldSpecRules` |
| Admin form behaviour in the browser (unsaved-changes warning, locale tabs, field errors) | `resources/js/admin/unsaved-changes.ts`, `resources/js/admin/locale-tabs.ts`, `resources/js/admin/field-errors.ts`, `resources/js/admin/edit-actions.ts` |
| Rich text editor and the markup it may write (`resources/js/components/admin/form/RichTextEditor.tsx`, `richTextAllowlist.json`) | TinyMCE configuration in `resources/js/admin/cms.js` (toolbar, plugins), `resources/js/admin/tinymce-theme.ts`. PHP has no server-side sanitizer: `src/models/translated_text/rich_text.rs` has no PHP counterpart and follows the editor. |
| Coordinates Field Kind and its map (`src/models/coordinates.rs`, `resources/js/components/admin/form/CoordinatesField.tsx`, `coordinatesMap.ts`, `GOOGLE_MAPS_BROWSER_KEY`) | `app/eraCms/Tools/ValueObject/Form/GeoMap.php`, `resources/views/admin/inputs/map.blade.php`, `resources/js/components/admin/AdminMapField.vue`, the `GMAPS_KEY` setting |
| Admin CSS (`resources/css/admin/`) | `resources/css/admin/` (same file names) |
| Admin labels and translations (`resources/js/i18n/`) | `resources/lang/it/admin.php`, `resources/lang/en/admin.php`, `resources/js/admin/lang/` |
| Admin Locale (`src/models/admin_user/mod.rs`, `src/http/middleware/admin.rs`, `resources/js/layouts/AdminLayout.tsx`). Departures decided in #171: the languages are those with Labels, not the `admin_lang` Domain; the default is `en`; content stays in the Primary Locale | `app/eraCms/Admin/Middleware/SetLocaleAdmin.php`, `RelationObject::locale()` |
| Admin login, session and roles (`src/http/handlers/admin/sessions.rs`, `src/http/guards.rs`, `src/models/admin_user/mod.rs`, `src/models/role/`). Departure decided in #191: a password change ends the admin sessions opened with the old one | `app/eraCms/Admin/Controllers/AuthController.php`, `app/eraCms/Admin/Middleware/`, `app/Models/AdminUser.php`, `app/Models/Role.php`, `resources/views/admin/auth/` |
| Admin Path (`ERACMS_ADMIN_PATH`, `src/config/`) | `config/eraCms/admin/path.php`, `config/eraCms/admin/path_shared.php` |
| Admin routes (`src/routes/admin.rs`) | `routes/admin/index.php` |
| Articles (`src/models/article/`, `src/models/article/list.rs`) | `app/Models/Article.php`, `app/Models/ArticleTranslation.php`, `app/eraCms/Domain/Article/` |
| Countries (`src/models/country/`) | `app/Models/Country.php`, `countries` in `config/eraCms/admin/list.php`, `database/migrations/2017_01_20_091159_create_countries_table.php`. In #143 the VAT rate is required in the database as well as the form. Both flags are non-nullable. EU membership defaults to false and active status to true. Departure decided in #208: the ISO code is saved in upper case, where PHP keeps the typed case and its case-insensitive column refuses the duplicate. |
| States (`src/models/state/`) | `app/Models/State.php`, `states` in `config/eraCms/admin/list.php` and `db/era_install.sql`. PHP shows Regions in no menu; the maintainer approved exposing them in Tools for `su`. Rust requires an existing Country and saves the active checkbox (initially checked). `country_id` is a foreign key with `restrict`, where PHP has only an index: no Country with Regions can be deleted, and the admin already refuses every Country deletion. The maintainer approved `Country` / `Nazione` instead of PHP’s `country_id` as the selector label. The admin does not use `code` or `zone`, so the Rust table drops them, though PHP declares `code` as `NOT NULL`: the Province port and a Regions seed must not expect them. Province deletion protection belongs with the referencing table (#226). |
| Socials (`src/models/social/`) | `app/Models/Social.php`, `socials` in `config/eraCms/admin/list.php` (and its `submodel` under `articles`), `db/era_install.sql`, `tests/Feature/Admin/SocialIconValidationTest.php`. Decided in #201: create and edit open as pages until the modal (#59); the sidebar nesting under Pages waits for #227; the image upload waits for #158 and shared media ownership, though the table already has `image_media_id` (ADR 0001) and the form does not draw the field. As in PHP, `icon` and `link` are nullable in the table and required by the form, the active checkbox starts unchecked, and `description` is kept but never drawn. `created_by` is dropped: PHP never writes it. The inline edits of title and link apply the form rules (#146). The four dump rows are Sample records in the Dummy profile. The list orders a missing position as MySQL does under PHP: first ascending, last descending, below even a stored minimum integer. |
| Domain Values (`src/models/domain/`) | `app/Models/Domain.php`, `app/Models/DomainTranslation.php` |
| Admin Users (`src/models/admin_user/list.rs`, `src/models/admin_user/form.rs`) | `app/Models/AdminUser.php`, `app/eraCms/Builders/AdminUserBuilder.php`, `app/eraCms/Admin/Middleware/AdminRole.php`, `AdminEditRole.php` (own record), `adminusers` in `config/eraCms/admin/list.php`. Departure decided in #194: the own record is open in the form, not to inline edits |
| Settings (`src/models/setting/`) | `app/Models/Setting.php` |
| Examples (`src/models/example/`, `src/models/example/list.rs`) | `app/Models/Example.php`, `app/Models/ExampleTranslation.php` |
| Media and image variants (`src/models/media/`, `src/config/media.rs`, `src/http/handlers/admin/media.rs`) | `app/Models/Media.php`, `config/eraCms/media.php`, `config/eraCms/image.php`, `resources/js/admin/media-upload-field.ts` |
| Translated Text and website locales (`src/models/translated_text/`, `src/config/website_locales.rs`) | `app/eraCms/Translatable/`, `config/translatable.php`, `config/laravellocalization.php` |
| Slugs (`src/models/slug.rs`) | `app/eraCms/Sluggable/`, `config/eraCms/slug.php` |
| Website pages (`src/http/handlers/home.rs`, `src/http/handlers/articles.rs`, `src/routes/web.rs`, `resources/js/pages/`) | `app/eraCms/Website/Controllers/PagesController.php`, `routes/frontend/index.php`, `resources/views/website/` |
| Website labels (`resources/js/i18n/`) | `resources/lang/it/website.php`, `resources/lang/en/website.php` |
| Migrations (`database/migrations/`) | `database/migrations/` |
| Installer (`src/console/install.rs`) and profile seeders (`database/seeders/`). Departures decided in #169: two Installation Profiles instead of one SQL dump, no confirmation that lets a populated database through, `--force` for that | `app/Console/Commands/EraInstall.php`, `app/Console/Commands/EraDbInstall.php`, `db/era_install.sql` |
| First Administrator command (`src/console/create_admin.rs`) | `app/Console/Commands/EraCreateAdmin.php` |
| Development accounts (`src/console/dev_users/`): created locally, deleted and checked before a deployment | None: decided in #169 |

When an area is missing from the table, search the PHP checkout by the glossary term (`GLOSSARY.md` in both repos) and add the row you found to this table.
