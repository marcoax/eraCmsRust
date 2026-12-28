# Lessons

The history of the ports made with this skill, newest first. [php-port.md](php-port.md) says how to score a run and classify an error. Rules live in `SKILL.md`, `php-port.md` and the guide; nothing here is a rule.

## 2026-12-23: Product (#207)

```text
Score: 64/86 (7 missing, 15 wrong) on the first independent comparison. The corrected rows were compared again: rows 32, 83 and 86 needed one more correction, not compared again.
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-6 | effort unknown
Agent: review | Claude Code | claude-opus-5-6 | effort unknown
```

Codex was out of quota, so the reviewer that rebuilt the list from PHP also compared it.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | The Export button was not drawn, though the plan asked for it drawn and disabled; the list test asserted its absence | Reviewer | Instruction present but not followed: the plan was not compared with the diff item by item | `PRODUCTS.actions.export` enabled, test corrected |
| 2 | Seven functions had no row: no filters, pagination, record count, mobile sort chips, copy and view off, session JSON writes, edit page buttons | Reviewer | Same; recurs from Category (#206) row 1 | Rows added |
| 3 | Rows 7, 42, 43, 55, 56, 57, 60 and 79 cited tests that did not assert the whole row | Reviewer | Same; recurs from Category (#206) row 2 | `tests/admin/products.rs` asserts steps, spans, hints, defaults and the `id` tie-breaker |
| 4 | Rows 32, 46, 68 and 69 rely on shared departures that no approval names | Reviewer | Same; recurs from Category (#206) row 4 | Listed in the PR for the maintainer |
| 5 | The reviewer took `cssClassElement` (4 columns) for the width of the whole field and the first correction followed it; it is the control alone, and the label takes 2 more | Browser and `container.blade.php` | Specific to this section | Half a row restored: `.span(6)` |

## 2026-12-23: Category (#206)

```text
Score: 30/52 (7 missing, 15 wrong) on the first independent comparison. The corrected rows were not compared again.
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-6 | effort unknown
Agent: review | Codex | gpt-6.2-sol | effort medium
```

An extension of the section #204 registered. The errors are in the table and its evidence; no field, column or action was missing from the code.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | Seven functions had no row: list total, dashboard filters, absence of filters, sort controls, cache, storage limits, sample defaults | Reviewer | Instruction present but not followed: four are in `shared-rows.md` or shared code | Rows added |
| 2 | Rows 10, 18, 19, 24 and 30 cited tests that did not assert the whole row | Reviewer | Same; recurs from Project (#204) row 2 | Two tests and stricter slug assertions added to `tests/admin/categories.rs` |
| 3 | The parity note said that every slug collision takes a suffix; a taken slug typed by hand is refused | Reviewer | Same: the row described the generated slug only | Note, row and test corrected |
| 4 | Rows 19, 25, 28, 29, 30, 35 and 39 rely on shared departures that no approval names | Reviewer | Same; recurs from Project (#204) row 3 | Listed in the PR for the maintainer |
| 5 | The test on the owners of sample media failed when Categories gained images | Test suite | Specific to this section | Test extended |

## 2026-12-23: Project (#204)

```text
Score: 30/52 (6 missing, 16 wrong) on the first independent comparison. Five of the missing are rows declared Not supported. The rows were not compared again.
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-6 | effort unknown
Agent: review | Codex | gpt-6-sol | effort medium
```

The reviewer also reported that the list and the category options leave out a record without a Primary Locale text. They join it as News and Article do, and the form always requires a Primary Locale title, so nothing was changed.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | The SEO counters (65 and 160) had no row | Reviewer | Instruction present but not followed: limits belong in the row of their field | Recorded |
| 2 | Rows 6, 14, 19, 21, 25, 27 and 40 cited evidence that did not assert the whole row | Reviewer | Same; recurs from HpSlider (#200) rows 2 and 3 | Recorded: a check on the table should replace the instruction |
| 3 | Rows 20, 24, 30, 32, 44, 46, 47, 50 and 51 took a shared rule or another section's precedent as approval | Reviewer | Instruction present but not followed: the general instruction to follow PHP does not approve a departure from it | To list in #204 for the maintainer |
| 4 | `abstract` has another Italian name in Article, so its validation message named the wrong field | Test suite | Specific to this section | Own name for the field in the input |

## 2026-12-23: HpSlider (#200)

```text
Score: 39/49 (1 missing, 9 wrong) on the first independent comparison.
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-6 | effort unknown
Agent: review | Codex | gpt-6-sol | effort medium
```

The reviewer found one code defect, the label of the status filter.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | The status filter was labelled Active, copied from Widget, where PHP says Status | Reviewer | Instruction present but not followed: each PHP label is compared, not taken from the sibling section | Label corrected |
| 2 | Rows 10, 11, 34, 42 and 47 (sort limit, page sizes, upload limits, timestamps, factory) cited tests that did not assert the whole row | Reviewer | Instruction present but not followed: recurs from Faq (#203) row 1 | Assertions added to `tests/admin/hp_sliders.rs` |
| 3 | Rows 3, 15 and 23 (dashboard filters, loading, selection) relied on shared code | Reviewer | Same; recurs from Faq (#203) row 2 | Checked in the browser |
| 4 | The two slides of PHP `DemoSeeder` and the factory image were not in the plan | Reviewer | Skill instruction missing: `php-port.md` names the dump, not `DemoSeeder`, as a source of records | Questions for the maintainer; `DemoSeeder` added to `php-port.md` |
| 5 | A slide could not be saved again with its own image: the input passed no current id to the rules | Implementer's test | Specific to this section | Fixed before the commit |
| 6 | The table and the input carried slug and SEO fields that PHP does not have and nothing uses. `translated_fields!` gave rich text only together with them, and the plan listed them as a departure instead of a missing shared capability. Widget (#205) has the same fields | Maintainer, after the PR | Skill instruction missing: only what PHP has and Rust lacks was checked, not the opposite | The macro takes the two options separately and the fields are removed; unused-field check added to `SKILL.md` steps 2 and 5 and to the review in `php-port.md` |

## 2026-12-22: News (#198)

```text
Score: 75/76 (0 missing, 1 wrong) on the first independent comparison. After the correction the row was confirmed.
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-6 | effort unknown
Agent: review | Codex | gpt-6-sol | effort medium
```

The first ported section with a many-to-many relation in its list, filter and form. The reviewer found no code defect.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | The issue, the plan and row 31 said create and edit wait for the modal of #59. PHP enables no `create-modal` or `edit-modal` for News: it opens pages, as Rust does | Reviewer | Instruction present but not followed: a shared row is copied only when it applies to the section | Row and `php-parity.md` corrected |
| 2 | The list of changed files left out `tests/admin/registry.rs`, which names every filter of every section | Full test suite | Gap in `docs/agents/admin-sections.md`: registering a section with filters changes that inventory | Test updated; guide change to propose |
| 3 | The mobile roles and the factory had no assertion | Implementer, checking this file before the review | Instruction present but not followed: recurs from Faq (#203) rows 1 and 2 | Assertions added to `tests/admin/news.rs` |

## 2026-12-22: Faq (#203)

```text
Score: 43/58 (5 missing, 10 wrong) on the first independent comparison. Three of the 5 missing were rows already marked Missing, as open questions for the maintainer. After the corrections every rechecked row was confirmed; the maintainer then approved rows 10, 30, 50 and 53.
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-6 | effort unknown
Agent: review | Codex | gpt-6-sol | effort medium
```

The first section open to every role, and the first with a required rich text. The reviewer found no code defect: the errors were in the evidence of the parity table.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | Rows 1, 16, 25, 41, 52 and 56 (count, page-size fallback, edit 404, image limits, atomic save and notice, factory title) cited tests that did not assert the whole row | Reviewer | Instruction present but not followed: a Ported row needs the actual assertion; recurs from Contact (#221) row 6 | Assertions added to `tests/admin/faqs.rs`; rows rechecked |
| 2 | Rows 3, 20 and 22 (dashboard filters, loading indicator, mobile card) relied on reading shared code | Reviewer | Same | Checked in the browser; mobile roles asserted |
| 3 | Row 50, the SEO status of each language, was marked Not supported, but the approved deferral names the search preview only | Reviewer | Instruction present but not followed: a departure needs its own approval; recurs from Contact (#221) row 2 | Deferral approved by the maintainer |
| 4 | The Retry action and the outcomes of the selection (deletable rows, partial failure) were not named | Reviewer | Instruction present but not followed: every shared row carries its rules | Rows 21, 27 and 32 completed |
| 5 | The plan did not ask about the inline clearing of `sort`, the destination of a single delete, the JSON endpoints and the SEO status | Implementer and reviewer, after the build | Instruction present but not followed: every unapproved difference is a question in the plan | Asked at the handoff and approved; recorded in `php-parity.md` |
| 6 | A required `Sometimes` field left out of the request was accepted, because validation skips it | Implementer's test | Gap in `docs/agents/admin-sections.md` | Refused in `FaqInput::rules`; guide change proposed |
| 7 | `mod.rs` re-exported `FaqFactory`, which no code outside the model names | Implementer, checking this file | Instruction present but not followed: recurs from Contact (#221) row 7 | Re-export removed |

## 2026-12-22: Contact (#221)

```text
Score: 32/37 (1 missing, 4 wrong). Of the 32 correct: 1 Not supported (#207).
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-6 | effort unknown
Agent: review | Codex | gpt-6-sol | effort medium
```

The second list-only section, and the first whose only write is an inline switch. The reviewer found no code defect: every error was in the parity table.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | The table said a page past the end is empty. Rust redirects to the last page, as PHP does in `useAdminList.ts` | Reviewer | Instruction present but not followed: `shared-rows.md` is the starting point, to be confirmed in the code | Row corrected |
| 2 | JSON create and duplicate (and update, left out) were marked approved on the Newsletter precedent, which covers the JSON read only | Reviewer | Instruction present but not followed: a departure needs the issue or the maintainer to state it (`php-parity.md` rule 2); recurs from Metric (#202) row 3 | Duplicate is refused by PHP too; the maintainer approved leaving out read, create and update for now. Rewording applied with row 5 |
| 3 | No row for the form save in one transaction | Reviewer | Instruction present but not followed: every shared row that applies is copied; recurs from Metric (#202) row 2 | Row added |
| 4 | The page-size row left out the fallback for an unsupported size, and the delete row the absent confirmation | Reviewer | Same as 3 | Rows corrected |
| 5 | Three shared differences (mobile page size, `page` in the URL of an empty list, no `#id` label) were marked approved with "Shared row" as the only evidence; `shared-rows.md` says that they differ, not that they were approved | Code review | Instruction present but not followed: same as row 2 | Maintainer approved the three differences for every list; recorded in `php-parity.md`. Rewording approved and applied to `php-port.md` |
| 6 | The factory row cited T6, which does not use the factory, and no test covered the inline notice | Code review | Instruction present but not followed: a Ported row needs the actual assertion; recurs from Widget (#205) row 6 | Row corrected; notice asserted in `tests/admin/contacts.rs` |
| 7 | `mod.rs` re-exported `ContactFactory`, which no code outside the model names | Code review | Instruction present but not followed: `docs/agents/model-layout.md`, `factory.rs` row, whose own example `NewsletterFactory` has the same problem | Re-export removed |

## 2026-12-19: Widget (#205)

```text
Score: 47/51 (2 missing, 2 wrong) on the first independent comparison; 52/53 (0 missing, 1 wrong) after the first corrections; final recheck 53/53 (0 missing, 0 wrong).
Implementation skill: eracms-rust-admin-module
Agent: implement | Pi | deepseek-v4.1-flash | effort unknown
Agent: review | Pi | deepseek-v4.1-flash | effort high
```

The first port of a section with five translated fields (shared `translated_text!`), the `#60` copy deferral and the `#158` image-upload deferral. No code defects were found by the reviewer; the errors were in the parity table and its evidence.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | The table had 49 rows while the merged PHP list had 51 functions: missing the shared active-filter count (`AdminList.php:110-115`) and the delete-cascade row (`db/era_install.sql:3011`). | Second dispatch | Instruction present but not followed: `php-port.md` requires every shared default and delete side effect as a row | Rows added and recompared |
| 2 | Row 26 marked factory defaults Ported although `WidgetFactory` omitted PHP's subtitle, description, random active and sort. | Second dispatch | Specific to this section | Factory matched PHP; row rechecked |
| 3 | Rows 27/40 had no #171 locale departure: the list title cell and title filter use the Primary Locale, while PHP uses the admin locale with fallback and searches every locale. | Second dispatch | Instruction present but not followed: a departure needs the issue or ADR recorded in the row | Row and `php-parity.md` updated |
| 4 | Row 35 said the link help matched PHP; the shared Link hint omits the Article id. Row 34 hid the shared no-server-sanitizer departure. Row 11 misdescribed the mobile roles. | Second dispatch | Same | Rows corrected |
| 5 | Rows 15 and 49 cited tests that do not assert the missing-ID 404 or the empty widget tables. | Second dispatch | Same | Tests added (`tests/admin/widgets.rs`, `tests/database/migrations.rs`) |
| 6 | Row 53 cited a delete test for the translation cascade, but the test only checked the widget row. | Third dispatch | Instruction present but not followed: a Ported row needs the actual assertion | Cascade assertion added; row rechecked |
| 7 | The first parity table predated the reviewer's updated code/table during the async comparison; rows 26/27/40 were fixed before the first comparison returned. | Workflow | Specific to this run: edit the table only after the PHP list is final, or freeze it before launching the comparison | Record |

## 2026-12-19: Tag (#199)

```text
Score: 24/29 (2 missing, 3 wrong or incomplete) on the first independent comparison.
Implementation skill: eracms-rust-admin-module
Agent: implement | Codex | unknown | effort unknown
Agent: review | Codex | unknown | effort unknown
```

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | The page-size row missed the mobile Filters toggle. The record label row missed PHP’s fallback to `#id` and whitespace normalization. | Separate parity review | Instruction present but not followed: `php-port.md` requires one row per shared behavior | Record the shared differences for follow-up with #234 |
| 2 | The delete row omitted the different redirect target and lacked evidence for a missing ID and the success notice. | Separate parity review | Instruction present but not followed: list defaults and delete notices need evidence | Document the shared redirect, test the 404, and check the notice in the browser |
| 3 | Empty-list page canonicalization and factory defaults had no rows. | Separate parity review | Instruction present but not followed: `php-port.md` requires pagination and the factory to be checked | Record empty-list canonicalization with the shared differences. Generate a title and slug in the factory |
| 4 | The first suite run had an obsolete navigation count and Pages submenu expectation after registration. | Rust suite | Instruction present but not followed: the module skill identifies section-count assertions as expected integration changes | Update the affected navigation assertions |

## 2026-12-19: Newsletter (#222)

```text
Score: 26/35 (8 missing, 1 wrong). Of the 26 correct: 2 Not supported (#238, #234).
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-5 | effort unknown
Agent: review | Codex | gpt-6.2-sol | effort medium
```

The first list-only section. The token Admin API (list and read) is outside the score: no section of the port has it. The second comparison confirmed every corrected row. The maintainer test passed.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | No row for the shared dashboard filters (title, group), the empty-list text, the delete status codes, permanent deletion, the delete notices, and the loading and error notices. All work except the notice of a failed request, which PHP shows inside the list (#234) | Reviewer | Instruction present but not followed: `php-port.md`, "Each shared default the section uses is a row"; recurs from Metric (#202) row 2 | Rewording approved and applied to `php-port.md` |
| 2 | No row for the JSON read of a record (`/api/edit/{model}/{id}`), which Rust does not have | Reviewer | Same as 1 | Record: maintainer approved the departure |
| 3 | `coalesce(coupon_code, '')` tied a missing coupon with an empty one | Reviewer | Specific to this section; the same mistake as Social (#201) row 2, on a text column | Fixed, with a test |
| 4 | The approved "timestamps never NULL" was only in the model: `table.timestamps()` creates nullable columns, so a NULL row would break the list | Reviewer | Gap in `docs/agents/admin-sections.md`: it does not say that `timestamps()` is nullable | Fixed in this migration; change approved and applied to the guide. The other sections have the same gap |

## 2026-12-18: Metric (#202)

```text
Score: 22/46 (10 missing, 14 wrong). Of the 22 correct: 4 Not supported (#227, #59 three times).
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-5 | effort unknown
Agent: review | Codex | gpt-6.2-sol | effort medium
```

The build wrote no parity table: the review session rebuilt it from the approved plan and the PR summary before the comparison. After the corrections the second comparison confirmed 14 of the 24 rows; the maintainer approved the other 10 or sent them to #234. The maintainer test was skipped by the maintainer's decision.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | No parity table with outcome and evidence before review; the PR carried a seven-row summary | Review session | Instruction present but not followed: `php-port.md`, "Before review, give each row one outcome" | Record |
| 2 | Shared defaults had no row: pagination, multi-key ordering, inline notice, transactional save, timestamps, cache flush, modal Cancel | Reviewer | Instruction present but not followed: `php-port.md` asks to read "the shared defaults behind whatever the entry leaves out"; recurs from State (#225) rows 1–2 | Rewording approved and applied to `php-port.md` (a81739d); tests added for pagination and the inline notice |
| 3 | Differences recorded nowhere as approved: empty `value` refused, NOT NULL `is_active` and timestamps, Primary Locale inner join, title limited to 255, blank Secondary title deleted | Reviewer | Instruction present but not followed: a departure needs the issue or the maintainer to state it (`php-parity.md` rule 2); recurs from Social (#201) row 1 and State (#225) rows 4–5 | Maintainer approved them; recorded in `php-parity.md`. Rewording applied with row 2 |
| 4 | Rows marked Ported where the source was a decision (#146, ADR 0003, #171, glossary) or where nothing is written (slug) | Reviewer | Specific to this section: follows from row 1 | Record: rows relabelled |
| 5 | Shared list differs from PHP: no three-key limit, delete confirmation without the question, bulk delete as one transaction, no cache flush | Reviewer | Specific to the shared list, not to this section | Record: #234 |

## 2026-12-18: Social (#201)

```text
Score: 39/39 (0 missing, 0 wrong). Of the 39 correct: 3 Not supported (#227, #158 twice), 2 Approved departure (#59), 2 out of scope.
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-5 | effort medium
Agent: review | Codex | gpt-6.2-sol | effort medium
```

The separate parity review accepted row 9 (unpositioned rows sort last on PostgreSQL, first on PHP's MySQL) as a disclosed difference; the cross-family code review then found it unapproved, so the score is 38/39 with it. The maintainer replied without running the maintainer test.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | `sort` is nullable as in PHP, and PostgreSQL puts NULL last in ascending order where MySQL puts it first; the build recorded the difference as a departure without approval | Code review | Instruction present but not followed: a departure needs the issue or the maintainer to state it (`php-parity.md` rule 2) | Record: fixed with a local order expression (b09e868) |
| 2 | The first fix used `coalesce(sort, -2147483648)`, which ties a stored minimum integer with NULL | Code review, re-check | Specific to this section | Record: sentinel below the integer range (db50033) |
| 3 | The inline HTTP test reloaded the row only after all five edits, so a write to the wrong column could pass | Code review | Instruction present but not followed: SKILL.md step 5, "inline edit of each writable column leaving the others unchanged" | Record: fixed (10956c0) |

## 2026-12-17: State (#225)

```text
Score: 21/26 (0 missing, 5 wrong, 0 Not supported). Excludes two approved deferrals: Province (#226) and seed data (#197).
Implementation skill: eracms-rust-admin-module
Agent: implement | Pi | gpt-6.3-astra | effort unknown
Agent: review | Pi | gpt-6.3-astra | effort unknown
Agent: review | Claude Code | claude-opus-5-5 | effort unknown
```

The Opus review, after the score, found rows 4 to 6; the maintainer's test found row 7. The menu row was counted correct, so the score is 20/26 with it.

| # | PHP inventory row | Difference | Found by | Cause | Action |
| --- | --- | --- | --- | --- | --- |
| 1 | 11 | PHP stops at three sort keys; the shared Rust list accepts more. | Not recorded | Instruction present but not followed: `php-port.md` asks to read "the shared defaults behind whatever the entry leaves out" | Record; the cross-section decision is open |
| 2 | 13, 18, 26 | Shared delete notice, Italian select-all wording and translated save notice differ. | Not recorded | Same as 1 | Record, no section-specific overrides |
| 3 | 19 | The Country selector shows Country/Nazione rather than the effective PHP `country_id`. | Not recorded | Specific to this section: the relation declares a translated label but PHP overrides it | Record: maintainer approved the translated label |
| 4 | Menu | PHP shows `states` in no menu (`home` false, `top-bar.show` false, no `tool`); Rust puts it in Tools at order 6, a PHP slot taken by another section. The issue asks for menu access without naming one. | Opus review | Instruction present but not followed: a departure needs the issue or the maintainer to state it (`php-parity.md` rule 2) | Record: maintainer approved Tools after review |
| 5 | Schema | `country_id` became a foreign key with `restrict`; PHP has only an index. Not listed as a departure. | Opus review | Same as 4 | Record: departure added to `php-parity.md` |
| 6 | Form | The required-Country message is defined twice, in `rules()` and in `StateInput::country_id()`: no shared required relation field exists. | Opus review | Instruction present but not followed: SKILL.md step 4, "stop and return to the plan" when a shared capability is missing | Record; issue for the shared field |
| 7 | Schema | The maintainer's development database kept the `make:migration` stub of `states` (id and timestamps only): it ran before the columns were written, so saving failed with `column "country_id" does not exist`. Tests and the browser review used fresh databases and missed it. | Maintainer test | Skill instruction missing: when to run `migrate` on the development database | Change approved and applied to SKILL.md step 4 |

## 2026-12-17: Social (rehearsal for #155, code discarded)

```text
Score: 25/29 (3 missing, 1 wrong). Of the 25 correct: 2 Not supported (#59, #158), 3 Approved departure.
Implementation skill: eracms-rust-admin-module
Agent: implement | Claude Code | claude-opus-5-5 | effort unknown
Agent: review | Codex | gpt-6-sol | effort unknown
```

The implementer was also the author of the skill, and the plan was approved for a disposable worktree, not by the maintainer. Expect a lower score from an agent that meets the skill for the first time.

| # | Error | Found by | Cause | Action |
| --- | --- | --- | --- | --- |
| 1 | The table said Social is outside the sidebar. PHP nests it under Pages, through `submodel` in the `articles` entry (#227) | Reviewer | Skill instruction missing: only the section's own entry is named as a source | Change approved and applied to `php-port.md` |
| 2 | No row for the hidden primary key | Reviewer | Skill instruction ambiguous: what does not count as a function | Change approved and applied to `php-port.md` |
| 3 | No row for the absence of casts, mutators and translations | Reviewer | Same as 2 | Same as 2 |
| 4 | No row for the `Mediable` relations, which neither form nor list uses | Reviewer | Same as 2 | Same as 2 |
| 5 | Two suites failed after the build: a section on the home dashboard also changes the `sectionCounts` that `admin::lists` and `admin::roles` assert | Test suite | Instruction present (other suites count sections), run after the build as asked | Record |
| 6 | The corrected table gave the unused `Mediable` relations #158 as evidence, which covers only the image field. The reviewer also asked for rows on the absence of filters, label texts and upload limits | Reviewer, second comparison | Same as 2: the size of a row is not defined | Same as 2 |
