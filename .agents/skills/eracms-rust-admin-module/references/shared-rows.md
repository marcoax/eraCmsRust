# Shared rows of the parity table

Functions every PHP list or form gets from shared code. Copy the rows that apply to the section into its [parity table](php-port.md#parity-table). The last column is the starting point, not evidence: confirm it, and read the [shared list decisions](../../../../docs/agents/php-parity.md#shared-admin-list) for what was decided in #234.

## List

| Function | PHP source | Rust |
| --- | --- | --- |
| Dashboard card and count, or its absence | `home` in the section entry | `SectionMenu` |
| Dashboard filters by title and group | `resources/js/components/admin/Dashboard/` | Shared |
| Page sizes and default | `app/eraCms/Admin/AdminList.php` | Shared |
| On mobile, page size visible when the section has no filters | `AdminListSearch.vue` | Differs: always behind the Filters button (#313) |
| Page past the end; `page` removed from the URL of an empty list | `useAdminList.ts` | First shared, second differs (#313) |
| Default order, with `id` as tie-breaker | `AdminSectionConfig.php` | Section declaration |
| Position of NULL in each sortable nullable column | MySQL: first ascending, last descending | PostgreSQL does the opposite: `SOCIALS`, `METRICS` and `NEWSLETTERS` each repeat an order expression that puts NULL below every stored value. One more use waits for, or builds, the shared one: #245 |
| At most three sort keys; unknown column, unknown or missing direction | `AdminListOrder.php` | Three keys, as PHP. Unknown column ignored, missing or unknown direction ascending (#234) |
| Empty-list text, loading indicator | `AdminListShell.vue` | Shared |
| Notice of a failed request, inside the list | `AdminListShell.vue` | Alert in the list; after a failed action, with "Refresh list" (#234) |
| Mobile card: title and meta columns | `ListMobileRole.php` | `MobileRole` |
| Record label, with `#id` when the title is blank | `AdminListRow.php` | Differs: no `#id` fallback (#313) |
| Select one, select the page | `AdminList.php` | Shared |
| Delete confirmation | `AdminListRow.php`, `resources/lang/*/admin.php` | Shared |
| Single delete: 403 for a refused role, 404 for a missing ID, permanent | `AjaxController.php` | Shared |
| Where a single delete leads: the section list | `AjaxController.php` | Differs: back to the previous page |
| Delete notice, with the count | `resources/lang/*/admin.php` | Shared, wording differs |
| Bulk delete, one request per row | `useAdminListMutations.ts` | One request, one transaction per record: a failure leaves the others deleted (#234) |
| Inline edit: refused columns, notice, cache flush | `AdminListFieldRequest.php`, `AjaxController.php` | Stricter: ADR 0003; no cache to flush (#234) |

## Form

| Function | PHP source | Rust |
| --- | --- | --- |
| Create and edit in a modal, with Cancel | `create-modal`, `edit-modal` in the section entry | Pages until #59 |
| Direct create and edit URLs, also when the buttons are off | `routes/admin/index.php` | 404 without a form, 403 for a disabled action |
| JSON read of one record, `/api/edit/{model}/{id}` | `routes/admin/api.php` | Not ported |
| Save in one transaction, timestamps, save notice | `AdminFormFieldsProcessor.php` | Shared |
| Cache flush on save | `app/eraCms/Tools/Cachable.php` | No cache to flush (#234) |
| Length of each text column | column type in `db/era_install.sql` | Refused by the field rule before the write |
| Factory defaults | `database/factories/` | Locate `#[factory(Model)]` in the model directory. Check `mod.rs` and, for migrated sections, `factory.rs` |
