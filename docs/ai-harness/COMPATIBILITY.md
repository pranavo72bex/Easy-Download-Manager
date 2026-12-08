# AI Harness Compatibility Audit

Phase 1 deliverable for `writing-block.md` §7. Evaluates the three candidate
open-source repositories against EDM's environment (CachyOS Linux, OpenCode CLI
v2.4.5, Rust toolchain 1.98.1, free models only) before any installation.

EDM does not use yt-dlp; no yt-dlp dependency or assumption is introduced by
any of these tools.

## Repository A — AgentMemory

| Field | Value |
|---|---|
| URL | https://github.com/rohitg00/agentmemory |
| License | Apache-2.0 |
| Purpose | Persistent project memory, cross-session context retention, automatic session/tool-event capture, memory recall, local-first operation |
| Supported OS | Linux, macOS, Windows (Node.js 20+) |
| OpenCode compatibility | Yes — capture plugin (`plugin/opencode/`) + MCP server; slash commands `/recall`, `/remember`; `opencode.json` top-level `mcp` key |
| Installation requirements | Node.js 20+ with npm/npx; `curl`, POSIX `sh`, `tar` for runtime setup |
| External dependencies | Node.js runtime; optional embedding model (`Xenova/all-MiniLM-L6-v2`, local, opt-in); no external DB by default |
| API requirements | None (keyless BM25 recall by default; `AGENTMEMORY_SECRET` for protected REST/MCP) |
| Integration decision | **INSTALL** — primary memory integration. Local-first, data stored outside the repo (`$XDG_DATA_HOME/agentmemory` or `~/.local/share/agentmemory`), no credentials in Git, works with free models. |

Notes:
- Not installed by default in this environment (Node.js was absent); installed to `~/.nvm` (user space, no system changes).
- Complementary to the existing `graphify-out/` knowledge graph: graphify = codebase structure knowledge; AgentMemory = session/tool-event memory. No overlap in data stored.

## Repository B — OpenCode++

| Field | Value |
|---|---|
| URL | https://github.com/whut09/opencode-plusplus |
| License | MIT |
| Purpose | Coding-agent reliability: context retrieval, task boundaries, protected-path policies, command evidence, verification gates, repair loops |
| Supported OS | **Windows only** (OpenCode Desktop application, per-user EXE installer) |
| OpenCode compatibility | Desktop app plugin only; CLI/MCP are "developer/compatibility surfaces … not required for daily use" |
| Installation requirements | Windows x64, OpenCode Desktop app, `opencode-plusplus-setup-win-x64.exe` |
| External dependencies | OpenCode Desktop (not the OpenCode CLI we run) |
| API requirements | None (offline by default) |
| Integration decision | **EXCLUDED** — Windows-first, targets OpenCode Desktop, not the OpenCode CLI on Linux. Per `writing-block.md` §1.B, do not force-install. Documented as an optional future integration; no source changes made to make it work. |

## Repository C — Alibaba Open Code Review

| Field | Value |
|---|---|
| URL | https://github.com/alibaba/open-code-review |
| License | Apache-2.0 |
| Purpose | Automated code review: bug detection, concurrency, security, error handling, changed-file analysis, structured review output |
| Supported OS | Linux, macOS, Windows (Git ≥ 2.41 — EDM has git 2.56.1 ✓) |
| OpenCode compatibility | Yes — OpenCode plugin + portable agent skills; **delegation mode** uses the host agent's own model and auth |
| Installation requirements | Node.js/npm (`npm install -g @alibaba-group/open-code-review`) or GitHub Release binary; Git ≥ 2.41 |
| External dependencies | Node.js runtime (npm path) or a release binary; a model provider (native mode) — not needed in delegation mode |
| API requirements | None in delegation mode (uses OpenCode's configured model) |
| Integration decision | **INSTALL** — delegation mode, no separate paid API key, review findings carry file path, line, severity, explanation, suggested correction. |

## Summary

| Repository | Decision | Reason |
|---|---|---|
| AgentMemory | Install | Persistent memory; Linux-compatible; OpenCode plugin + MCP; free-model OK |
| OpenCode++ | Exclude | Windows-only, OpenCode Desktop app; not usable on this Linux/CLI setup |
| Open Code Review | Install | Delegation mode; Linux-compatible; no paid API; structured findings |

Smallest useful combination: **AgentMemory + Open Code Review**. No custom harness framework is created. Existing OpenCode, CLAUDE.md, and AGENTS.md configuration is preserved (merged additively, never overwritten).
