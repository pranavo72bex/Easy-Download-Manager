# AI Development Harness

EDM's AI-assisted development environment, built from existing open-source tools
rather than a custom framework. It is independent of any one AI assistant, model
provider, IDE, or programming language.

## Integrated repositories

| Repository | Role | Decision |
|---|---|---|
| [AgentMemory](https://github.com/rohitg00/agentmemory) | Persistent project memory, cross-session context | Installed (Phase 2) |
| [Open Code Review](https://github.com/alibaba/open-code-review) | Automated code review, structured findings | Installed (Phase 3, delegation mode) |
| [OpenCode++](https://github.com/whut09/opencode-plusplus) | Coding-agent reliability harness | Excluded (Windows-only, OpenCode Desktop app) |

## How to use

Start the AgentMemory memory server (in a separate terminal):

```bash
agentmemory
```

Review a change with Open Code Review (delegation mode uses OpenCode's model):

```bash
ocr delegate preview
```

Recall project memory from OpenCode:

```
/recall <what you need to remember>
/remember <what to preserve>
```

See each document for details:

- `ARCHITECTURE.md` — universal three-layer architecture
- `COMPATIBILITY.md` — evaluated repositories and integration decisions
- `INSTALLED_TOOLS.md` — installed versions, pins, uninstall/rollback
- `bot-workflow.md` — how each bot iteration improves on the last (context, checks, lessons)

## Verification results

| Check | Result |
|---|---|
| AgentMemory capture + recall (REST API) | PASS — memory saved and retrieved |
| AgentMemory persistence across server restart | PASS — pre-restart memory found after restart |
| AgentMemory health endpoint | PASS — `{"status":"ok"}` at `:3111`; viewer `200` at `:3113` |
| Open Code Review `ocr` installed | PASS — v1.14.9 linux/amd64 |
| Open Code Review delegation mode (`ocr delegate preview`) | PASS — runs with OpenCode's model, no API key |
| Open Code Review rule pipeline on Rust (`ocr delegate rule`) | PASS — structured rule groups displayed |
| EDM source modified? | NO — only new `docs/ai-harness/` files |
| yt-dlp dependency or assumption | NONE — none in EDM or the harness |
| Existing OpenCode/CLAUDE.md/AGENTS.md config overwritten? | NO — additive only |

## Safety

- No EDM functionality is changed.
- No yt-dlp dependency or assumption is introduced.
- Existing OpenCode, CLAUDE.md, and AGENTS.md configuration is preserved.
- Credentials and secrets stay out of Git.
- Nothing is committed or pushed automatically.

### Phase 5 read-only reliability review of `crates/edm-core/src/download.rs`

Findings are evidence-based, no source was modified, no yt-dlp assumptions:

**What holds (complies with project rules):**
- No `panic!`, `todo!`, `unimplemented!` anywhere in the file.
- `unwrap` appears only as safe fallbacks (`unwrap_or`, `unwrap_or_default`) — lines 485, 505, 586, 711.
- Errors propagated with `.await?` — lines 518, 591, 599, 601.
- Pause/resume/cancel treated as non-failure: `Error::Paused | Error::Cancelled` returned early — line 659.
- HTTP/1.1 refusal retried over HTTP/2 — lines 573-577.
- Mirror disagreement: each mirror tried alone, fails only when none left — lines 633-664.
- Changed file: staged parts discarded and refetched — lines 691-696.
- Ledger written only after bytes are flushed (module doc, lines 10-12).

**Observed risks worth a follow-up (read-only observations, not changes):**
- `first_byte_us` running average updated with `Ordering::Relaxed` under concurrent connections — lines 488-494 (concurrency soundness).
- `source()` computes `(index + attempt) % sources.len()` — division-by-zero panic if `sources` is empty — lines 528-529 (no guard visible in this snippet).
