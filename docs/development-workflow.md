# Development workflow

This document defines the project-wide collaboration workflow for implementation, documentation, configuration, and workflow changes.

## 1. Inspect before changing

- Inspect the current repository state and the relevant source files before proposing or implementing changes.
- Read `docs/agent.md` first when the task depends on project architecture or conventions.
- Consult the task-specific sources of truth linked from `docs/agent.md`.
- Treat the current implementation as authoritative for what exists. Treat each document according to the responsibility assigned to it.
- Do not infer missing requirements. Ask before making consequential decisions that are not covered by the project documentation.

## 2. Create or continue a task branch

For a new task:

1. Fetch the latest `master`.
2. Create a dedicated branch from that commit.
3. Use a descriptive branch name, such as `feature/add-floor-plan-endpoints`, `fix/bssid-assignment-validation`, or `docs/update-development-guidance`.

For follow-up changes to an existing task, continue on its existing branch unless instructed otherwise.

Never implement or commit task changes directly on `master`.

## 3. Implement and document

- Keep changes focused and follow existing project conventions.
- Add or update tests where appropriate.
- Keep source code, database schema, API contract, tests, and documentation consistent.
- Update every document whose information is affected. Remove obsolete or contradictory guidance.
- Do not make consequential architectural decisions silently.

## 4. Verify

Run relevant checks whenever the available environment permits. Include focused checks for the changed area and broader checks when appropriate.

Report exactly which checks were run, which passed or failed, and which could not be run. Never claim a check passed unless it was executed successfully.

## 5. Commit and push

- Commit changes to the task branch with a descriptive commit message.
- Push the task branch to GitHub.
- Never push directly to `master`.
- Do not overwrite user changes or push unrelated modifications.
- Report the branch name, resulting commit(s), and a link to the branch or pull request.

A pull request may be created when useful for review. The user retains final authority over the implementation.

## 6. Synchronize with master

Create new task branches from the latest `master`. Before opening a pull request, compare the feature branch with the current `master`:

- If the feature branch is **behind** `master` (there are commits on `master` that are not in the feature branch), recommend merging the latest `master` into the feature branch before opening the pull request. Resolve conflicts carefully, preserving the intent of both sides, then verify, commit, and push the result.
- If the feature branch is equal to or ahead of `master` and is not behind, do not recommend a merge. Being ahead means the feature branch contains additional commits; that alone is not a reason to merge `master`.
- Make this recommendation only when the branch is behind. Do not merge `master` automatically; wait for the user's explicit approval before performing the merge.

## 7. Pull requests and final merge

- Create or update a pull request targeting `master` when requested or useful for review.
- Report the checks and review status accurately.
- The user reviews and merges the feature branch into `master`.
- Never merge a feature branch into `master` yourself.
- Do not close or delete branches, create releases, or perform unrelated repository operations unless explicitly requested.

## 8. Reporting

For implementation work, summarize:

1. Branch name.
2. Changes made and relevant design decisions.
3. **Test changes:** list added, changed, and deleted tests by name, each with a one-sentence reason. Also state when no test changes were needed and why.
4. Checks executed and their results.
5. Checks not executed and why.
6. Commit SHA(s).
7. Branch or pull request link.

Keep explanations concise and distinguish verified facts from assumptions. Do not report a test as added, changed, or deleted unless the corresponding test source was actually modified.
