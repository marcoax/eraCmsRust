---
name: eracms-rust-implement-spec
description: Implement a GitHub ticket or supplied spec in eraCmsRust.
model: sonnet
---

# Implement an eraCmsRust ticket

## Establish the scope

For GitHub, follow `docs/agents/issue-tracker.md` to read the ticket, comments, parent spec and open blockers. Interpret labels using `docs/agents/triage-labels.md`. A `teach` ticket belongs in a maintainer-led session. Outside that session, report it as blocked and stop.

For a supplied spec, start from its text. In either case, separate this change's observable outcomes and required tests from later work.

Record the starting revision, branch, and staged, unstaged, and untracked changes. Honor the caller's checkout and branch choice. For a manual implementation starting on clean `main`, create a ticket branch from the intended base. In a series, verify that prerequisite changes are present on that base before treating a closed dependency as available.

## Trace the behavior

Before planning, follow `docs/agents/domain.md` and check the applicable rules in `CODING_STANDARDS.md`. Use `writing-laravel-rust-apps` for installed framework APIs.

- For a ticket that adds a new Admin Section, or the first one of an existing model, hand it to the `eracms-rust-admin-module` skill and follow that instead of the rest of this one, its handoff lines included.
- For an Admin Section or any admin route, form, list, field or save, follow `docs/agents/admin-sections.md`. Name the shared owner and the files a second section would change. If reuse requires another shared change, surface the missing capability and its migration phase before expanding scope.
- For PHP parity, follow `docs/agents/php-parity.md`. Trace the original operation and identify any approved departure.

Trace each criterion from entry point to observable result. Before editing, briefly name the symbols to reuse or change and the evidence planned for each criterion. If requirements conflict or a shared change affects other callers outside scope, resolve that decision with the maintainer before editing the affected path.

## Implement and verify

For a state change, establish a starting value that makes a no-op fail the test. For example, show an existing secondary translation on edit, clear it, then reload to verify removal.

Choose checks by behavior:

- For shared fields or queries, trace readers, writers and existing records. Exercise migrations on a disposable test database. Test database invariants with direct writes.
- For access changes, exercise direct requests under the relevant identities. For new or moved browser writes that require CSRF protection, send same-origin requests as an authorized user with missing, invalid and valid tokens. Assert the error and unchanged state on rejection.
- For Inertia, check response props against the consuming TypeScript types and page. For visual or interaction criteria, use `running-the-app` and observe the affected state in the browser. For interactive saves, compare the displayed value, submitted payload and reloaded result. Inspect the DOM first. Reserve reduced screenshots for the final appearance or a PHP comparison.
- For scheduled or queued work, verify dispatch at the boundary and the resulting behavior where the work executes.

Run the ticket's requested tests and the applicable project checks from `.vite-hooks/pre-commit` and `.github/workflows/ci.yml`. Verify that a filtered test command actually ran the intended tests. Send long output to a file outside the checkout and print only the failures and the final summary, keeping the command's exit status. If two attempted fixes fail the same check, verify their shared assumption against the code or failure before trying another.

## Hand off for review

Inspect the final diff, including new files, against the starting state and `CODING_STANDARDS.md`. For Admin Sections, include the second-use diff and explain any PHP departures. Check that the names and locations of new symbols are discoverable from the domain terms used in the ticket. For each acceptance criterion, report a test, command result, or observed behavior. Identify any missing evidence and who owns a deferred check.

Use `ready_for_review` when the behavior is complete and the required checks pass, `needs_work` for an incomplete change or a failed required check, and `blocked` for a missing prerequisite that prevents completion.

For a manual invocation, summarize the change, verification, gaps, and status. For an orchestrated invocation, return the caller's requested format with the starting revision, changed paths, reuse decisions, evidence, and outstanding risks. Include the implementation record in either handoff, using `unknown` for unavailable metadata:

```text
Agent: implement | <harness> | <model ID> | effort <level>
```

When authorized to publish, include the following line once in the PR description and in the issue's implementation update, alongside the status. Skip the comment if an existing one already carries it. If someone else publishes, put the line and the proposed comment in the handoff.

```text
Implementation skill: eracms-rust-implement-spec
```

Commit, push, publish issue comments, open or edit a PR, or close the ticket only when authorized by the caller.
