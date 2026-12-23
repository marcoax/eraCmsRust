# Porting a section from eraCms PHP

Read with [SKILL.md](../SKILL.md) when PHP has the entity.

## Parity table

Before the plan, read the whole PHP section:

- every mention of the section key in `config/eraCms/admin/list.php`: its own entry and others' (`submodel`);
- the model: `getFieldSpec()`, `addValidation()`, `$fillable`, casts, mutators, traits, relations;
- its table **and rows** in `db/era_install.sql`, and its records in `database/seeders/DemoSeeder.php`;
- any builder, observer, presenter, policy, form or list template, factory, and the tests that name it;
- the labels it uses in `resources/lang/it/admin.php` and `resources/lang/en/admin.php`, each taken from the PHP entry and never from a sibling Rust section;
- the shared defaults behind whatever the entry leaves out (`DataTypeFactory`, the `*Object` class of each field, the list and action classes, the save processors and inline request). Their rows are already written in [shared-rows.md](shared-rows.md).

For each distinct PHP field configuration, trace the effective type through `app/eraCms/Admin/Dictionary/`, the field object or array and `Admin/Decorators/DataTypeFactory.php`. Follow `Admin/Helpers/AdminFormResolverComponentTrait.php` to the actual decorator or view and locate any query. Record the relevant symbols in the existing parity row. Check the write path separately. For example, Article and Social both call a field `image`, but use `MEDIA` and `FILEUPLOAD` respectively.

List every **function** of the section, one row each: every column (with kind, order and inline edit), every filter, the default order, every action, the roles, the menu placement, every form field (with kind, required, rules, default, visibility), every relation, every translated field, every media field, every save or delete side effect, and the initial records. One row per item, with its labels, rules and limits in that row. A hidden primary key, the absence of something, and trait relations that neither list nor form uses are not functions. A setting that PHP turns off is a row only when Rust would turn it on. Code outside the admin section (website widgets, presenters) is named once under the table as out of scope.

| # | Function | PHP source | Rust | Outcome | Evidence |
| --- | --- | --- | --- | --- | --- |

Start the table from [shared-rows.md](shared-rows.md): copy every row that applies, then add the section's own. Keep the table in the [plan file](../SKILL.md#the-plan-file): the build fills it, the reviewer reads it and the PR description carries it.

The plan shows the first three columns with the intended outcome. Where PHP contradicts itself (fieldspec against table, for example), ask.
Every row where Rust differs from PHP and no default, issue or ADR already decides it, including a limit, a NOT NULL or a rule that PHP leaves to the database, is a question in the plan; its Evidence names where the maintainer or an issue approved it.

Before review, give each row one outcome:

| Outcome | Evidence |
| --- | --- |
| Ported | A passing test or HTTP check, plus the Rust file and symbol |
| Approved departure | A link or quote of the approval for this very function: plan, issue or ADR. "Shared row", or the precedent of another section, is not an approval |
| Not supported | The issue covering the missing capability |
| Missing | None: the work is not finished |

Then open the test each Ported row names and confirm that it asserts every value in the row.

## Separate review

Launch it yourself as part of the port: using this skill is the maintainer's request for it. Use the `review_other_family` tool where it exists, otherwise a new subagent. A reviewer with a clean context, neither this session nor a fork of it, works in two dispatches. The order matters: the list must be independent of the table.

1. **Rebuild.** Give it the entity, the PHP checkout path, the two lists above (what to read, what counts as a function) and the Function column of `shared-rows.md`. Say nothing of the table, the Rust code or what was left out. It returns its own numbered list with file and line.
2. **Compare.** Give it its own list, the table, the Rust checkout and the base commit. For each function on either list it reports *confirmed*, *wrong* or *missing*, opening the Rust code and the named test. It then reads the migration and the input for the opposite case: a column or field that PHP does not have and no approved row explains is *wrong*, also when shared code brings it. It edits nothing.

Add every function it found that the table lacked as a Missing row. One Missing or wrong row makes the status `needs_work`; fix it, then have the corrected rows compared again.

## Score and lessons

The score is fixed at the first comparison, before any correction: `correct/total (missing, wrong)`, for example 21/24 (2 missing, 1 wrong). Total is every function on the merged list. A row is correct when the reviewer confirmed its outcome, so an honest *Not supported* counts; report how many those are beside the score.

Append the run to [lessons.md](lessons.md), the history that shows whether an error recurs: open it only now. Record every error, including those found later by the reviewer, the maintainer or after the merge. Give each one cause:

| Cause | Action |
| --- | --- |
| Skill instruction missing or ambiguous | Propose a change to the skill |
| Gap in `docs/agents/admin-sections.md` | Propose a change to the guide |
| Instruction present but not followed | Record; when it recurs, propose an automated check, or a rewording |
| Specific to that section | Record |

A proposal is a diff shown to the maintainer. It reaches the skill or the guide only after approval, in its own commit. When a recorded error recurs, propose a rewrite of its rule rather than a second rule. A shared function the table missed becomes a row of `shared-rows.md`.
