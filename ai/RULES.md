# AI Agent Rules

Standing workflow rules for AI agents working on this repository.

## 1. Always link the relevant PR when closing an issue

Never close an issue silently. Every closed issue must point to the relevant pull request(s).

- **When a fix PR resolves an issue:** put `Closes #<issue>` or `Fixes #<issue>` in the PR body so GitHub auto-closes the issue and cross-links the PR on merge. Keep the `Closes #<issue>` line in the final merge/squash commit message too.
- **When closing an issue manually** (superseded, duplicate, merged without a closing keyword, or closed as not planned): before calling close, post a comment on the issue containing the relevant PR URL (and merge commit SHA if merged). Then close the issue.
- **When closing a superseded pull request:** post a comment on the old PR with the replacement PR URL (and a brief reason) before closing.

## 2. Attribution in PR bodies

Every pull request opened or updated for code work by an AI agent must include a short attribution footer at the bottom of the PR body:

```text
Model: <model name> · Thinking level: <thinking level>
```

- State the model name accurately.
- Only state a thinking level you actually know; never invent one. If the runtime does not expose it, write `not exposed in runtime`.

## 3. Verify before requesting merge

Before opening a code PR:

- `cargo test --all-targets` passes.
- `cargo clippy --all-targets -- -D warnings` passes.
- Prefer small, focused diffs without unrelated formatting churn.
