# AI Harness Architecture

Three layers, per `tools.md` §3. Shared rules live in one common source of truth;
thin assistant-specific files point at it.

## Layer 1 — Shared AI Development Resources (assistant-independent)

These are the authoritative, portable sources of truth:

- `AGENTS.md` — project-specific development rules (the behaviour contract,
  development loop, token efficiency, safety rules, glossary)
- `CLAUDE.md` — Claude Code instructions (behaviour contract, autonomous rules)
- `docs/ai-harness/` — this harness: README, architecture, compatibility,
  installed tools
- `docs/ai-skills/` — EDM skill pages (engine, desktop, android, testing, etc.)
- `docs/behaviour-contract.md` — what a person does and what then happens
- `docs/gaps.md` — ranked work list
- `docs/decisions.md` — technical decisions and approaches tried/dropped
- `docs/how-it-works.md` — app + extension fit together
- `crates/` source — Rust download engine, networking, storage, extension
- `graphify-out/` — codebase knowledge graph (code structure knowledge)

These are **not** duplicated into assistant-specific files.

## Layer 2 — AI Assistant Integrations (assistant-specific, thin)

OpenCode (primary agent on this machine):

- Project config merged additively — never overwritten:
  - AgentMemory MCP server entry + capture plugin
  - Open Code Review skill/plugin (delegation mode)
- Existing providers, models, agents, MCP servers, skills, permissions, and
  commands are preserved.
- No `opencode.json` existed before this harness; any project config added is
  additive only.

Other assistants (Claude Code, Codex, Copilot CLI, Gemini CLI, etc.) can reuse
the same Layer 1 resources through their native MCP/skills formats; only thin
adapter files are added per assistant, consistent with the shared rules.

## Layer 3 — Development and Verification Tools (assistant-independent)

EDM's existing tooling (no new framework):

- `cargo test --workspace` / `cargo xtask test --profile ci` — Rust tests
- `cargo clippy --workspace --all-targets -D warnings` — linting
- `cargo fmt --check` — formatting
- `cargo xtask layers` — module/size boundaries
- `cargo xtask privacy` — no telemetry/phones-home enforcement
- `scripts/human-qa.py` — behaviour contract QA (visible window)
- `scripts/app-check.py` — drives the built binary
- `scripts/chrome-check.py` / `scripts/firefox-check.py` — real browser hand-off
- `scripts/gaps-check.py` — validates `docs/gaps.md` shape
- `scripts/comment-rows-check.py` — no stale gap references in comments

AgentMemory's local server (`http://localhost:3111` API, `http://localhost:3113`
viewer) sits beside these, binding to loopback only.

## Boundaries kept

- EDM engine crates never import GPUI or any window toolkit (`cargo xtask layers`).
- No `unsafe` without `// SAFETY:` comment.
- No new dependency without a commit message justifying it.
- No `unwrap`/`expect`/`panic` in shipped code.
- File over 800 lines or function over 150 lines fails `cargo xtask layers`.
