# Lessons

The history of the ports made with this skill, newest first. [php-port.md](php-port.md) says how to score a run and classify an error. Rules live in `SKILL.md`, `php-port.md` and the guide; nothing here is a rule.

## 2026-12-17: State (#225)

```text
Score: 21/26 (0 missing, 5 wrong, 0 Not supported). Excludes two approved deferrals: Province (#226) and seed data (#197).
Implementation skill: eracms-rust-admin-module
Agent: implement | Pi | gpt-6.3-astra | effort unknown
Agent: review | Pi | gpt-6.3-astra | effort unknown
```

| PHP inventory row | Difference | Cause | Action |
| --- | --- | --- | --- |
| 11 | PHP stops at three sort keys; the shared Rust list accepts more. | Instruction present but not followed: shared ordering defaults not compared | Keep shared behaviour pending a cross-section decision. |
| 13, 18, 26 | Shared delete notice, Italian select-all wording and translated save notice differ. | Instruction present but not followed: shared messages not compared | Record, no section-specific overrides. |
| 19 | The Country selector shows Country/Nazione rather than the effective PHP `country_id`. | Specific to this section: the relation declares a translated label but PHP overrides it | Maintainer approved the translated label after review. |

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
| 5 | Two suites failed after the build: a section on the home dashboard also changes the `sectionCounts` that `admin_lists` and `admin_roles` assert | Test suite | Instruction present (other suites count sections), run after the build as asked | Record |
| 6 | The corrected table gave the unused `Mediable` relations #158 as evidence, which covers only the image field. The reviewer also asked for rows on the absence of filters, label texts and upload limits | Reviewer, second comparison | Same as 2: the size of a row is not defined | Same as 2 |
