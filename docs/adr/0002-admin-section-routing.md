# Register standard admin routes from the Admin Section registry

Accepted for [#140](https://github.com/marcoax/eraCmsRust/issues/140). Implementation is pending.

Today a developer can remove a section from `SECTIONS` and still reach its routes. The menu also holds the form links, so the declaration that shows a command can disagree with the router. Domain Value already exposes bulk deletion but lacks the single DELETE route needed to apply the same refusal to both requests.

## Decision

Use the explicit `SECTIONS` registry in `src/config/admin_list.rs` to register each Admin Section’s standard routes at startup. PHP resolves a model from `{section}` on each request. Rust can bind typed handlers when registering each entry, preserving model binding, input validation and generated URLs without a second list of models in the router.

Declare the model type once on `ListSection`. Read its explicit `AdminSection::SECTION` key, which stays stable across model renames and supplies the public URL segment and React's `section.key`. Keep capabilities and link generation with that declaration. Restrict `SectionMenu` to presentation. Removing a menu entry leaves the routes reachable by authorized users.

## Consequences

- Every list has four standard routes. Implementing `AdminForm` makes a section eligible for four additional routes. Explicit opt-in exposes them together. This lets a section offer inline edits before it has a form.
- A missing form has no routes. A configured action can be forbidden even when its route exists. Use one authorization decision for the list commands and direct requests, enforced by middleware. A disabled action denies even `su`.
- Register suggestions once across sections. Resolve the visible filter from the requested section. Keep uploads shared and Article placeholder generation explicit. Optional list features appear only when configured and authorized.
- Adding another standard section changes its local declarations, model, translations and tests. The route file and other Admin Sections stay unchanged.

The [extension guide](../agents/admin-sections.md#registration-and-access) defines the route matrix, defaults and regression checks. Field-level inline persistence belongs to [#146](https://github.com/marcoax/eraCmsRust/issues/146).
