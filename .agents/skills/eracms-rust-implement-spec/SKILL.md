---
name: eracms-rust-implement-spec
description: Implement an eraCmsRust ticket or supplied spec, with evidence for each acceptance criterion. Use when asked to implement a ticket or spec in this repo.
model: sonnet
---

# Implement an eraCmsRust ticket

## Establish the scope

For a GitHub ticket, follow `docs/agents/issue-tracker.md` to read the issue, its decisions, and open dependencies. Read the linked parent spec for constraints inherited by this ticket. For a supplied specification, work directly from its text. Identify the observable outcome, the tests explicitly requested, and any work assigned to later tickets.

Record the starting revision, branch, and staged, unstaged, and untracked changes. Honor the caller's checkout and branch choice. For a manual implementation starting on clean `main`, create a ticket branch from the intended base. In a series, verify that prerequisite changes are present on that base before treating a closed dependency as available.

## Trace the behavior

Follow `docs/agents/domain.md` for the relevant vocabulary and decisions. For a port, take behavior from the original eraCms when the spec calls for parity, and implementation from the Rust checkout. `docs/agents/php-parity.md` gives the PHP checkout, the parity rules and where each area lives in it.

Trace each acceptance criterion from its real entry point to the result the caller observes. Before editing, give a short brief naming the paths or symbols to reuse, the changes they need, and the evidence planned for each criterion. If an existing decision contradicts a criterion or extending a shared mechanism would change behavior outside the ticket, identify the conflict and resolve the scope with the caller.

## Implement and verify

Use the area skills listed in `AGENTS.md` as the work reaches them.

Choose checks from the behavior that changes:

- For shared model fields or queries, trace writers and readers, including existing records. Exercise a schema change against a disposable test database using the project's migration setup.
- For access changes, exercise the protected route with the relevant identities and assert the resulting access decision. For rejected writes, verify the expected error and persisted state.
- For Inertia pages, verify the response props and the consuming page together. For visual or interaction criteria, exercise the affected state in the browser and record what was observed. Start the app as the `running-the-app` skill says. Check structure, text and state through DOM reads first (the accessibility tree, page text, or a script querying the element); take a screenshot, at reduced scale, only for the final visual result or a comparison with eraCms PHP.
- For scheduled or queued work, verify dispatch at the boundary and the resulting behavior where the work executes.

Run the ticket's requested tests and the applicable project checks from `AGENTS.md` and `.github/workflows/ci.yml`. Verify that a filtered test command actually ran the intended tests. If two attempted fixes fail the same check, verify their shared assumption against the code or failure before trying another.

## Hand off for review

Inspect the final diff, including new files, against the starting state. Check that the names and locations of new symbols are discoverable from the domain terms used in the ticket. For each acceptance criterion, report a test, command result, or observed behavior. Identify any missing evidence and who owns a deferred check.

Use `ready_for_review` when the behavior is complete and the required checks pass, `needs_work` for an incomplete change or a failed required check, and `blocked` for a missing prerequisite that prevents completion.

For a manual invocation, summarize the change, verification, gaps, and status. For an orchestrated invocation, return the caller's requested format with the starting revision, changed paths, reuse decisions, evidence, and outstanding risks. Include the implementation record in either handoff, using `unknown` for unavailable metadata:

```text
Agent: implement | <harness> | <model ID> | effort <level>
```

Include this line once in the PR description and in the issue's implementation update, alongside the status; skip the comment if an existing one already carries it. If someone else publishes, put the line and the proposed comment in the handoff.

```text
Implementation skill: eracms-rust-implement-spec
```

Commit, push, publish issue comments, open or edit a PR, or close the ticket only when authorized by the caller.
