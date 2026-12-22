# Repository Rules for AI Agents

Detailed AI agent rules live in the **`ai/` directory**. Before editing code, opening or updating pull requests, or closing issues, **read and follow `ai/RULES.md`** (and any other Markdown files in `ai/`).

This file is the cross-tool entry point (`AGENTS.md` is supported by Codex, Copilot, Cursor, Gemini CLI, and other agents). `AGENTS.md` does not expand `@imports`, so the instruction above tells agents to read `ai/RULES.md` with their file tools.

## Key rules summary (full details in `ai/RULES.md`)

- **Closing issues:** never close an issue without a visible link to the relevant PR(s).
  - Prefer `Closes #<issue>` / `Fixes #<issue>` in PR bodies and merge commit messages so merging auto-closes and cross-links.
  - For manual closes, comment on the issue with the relevant PR URL and merge commit SHA first, then close.
  - When closing a superseded PR, comment with the replacement PR URL first.
- **PR attribution footer:** end every code-work PR body with:
  `Model: <model name> · Thinking level: <level>` (use `not exposed in runtime` if unknown — never guess a level).
- **Before requesting merge:** `cargo test --all-targets` and `cargo clippy --all-targets -- -D warnings` must pass; keep diffs focused without unrelated formatting churn.
- **Confirmation discipline:** show changes and get explicit user confirmation before merging PRs or closing issues.
