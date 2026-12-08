# Installed AI Harness Tools

Versions, pins, install source, and rollback instructions for each integrated
repository. Runtime-generated data (AgentMemory memories) lives outside this
repository and is not tracked in Git.

## AgentMemory — persistent memory

| Field | Value |
|---|---|
| Repository | https://github.com/rohitg00/agentmemory |
| Version | 0.9.35 |
| Install source | `npm install -g @agentmemory/agentmemory@latest` |
| License | Apache-2.0 |
| Role | Persistent project memory, cross-session context retention |
| Data directory | `$HOME/.local/share/agentmemory` (via `AGENTMEMORY_DATA_DIR`) — outside the repo |
| API | `http://localhost:3111` (loopback only); viewer `http://localhost:3113` |
| OpenCode integration | MCP server entry (`@agentmemory/mcp`) + capture plugin (`plugin/opencode/`) |
| Slash commands | `/recall`, `/remember` |

Start the server (separate terminal):

```bash
agentmemory
```

Verify health:

```bash
curl -fsS http://localhost:3111/agentmemory/livez
```

### Rollback

```bash
agentmemory stop
agentmemory remove            # uninstall everything agentmemory created
npm uninstall -g @agentmemory/agentmemory
```

## Open Code Review — automated code review

| Field | Value |
|---|---|
| Repository | https://github.com/alibaba/open-code-review |
| Install source | `npm install -g @alibaba-group/open-code-review` (or GitHub Release binary) |
| License | Apache-2.0 |
| Role | Structured code review: bug detection, concurrency, security, error handling |
| Mode | **Delegation mode** — uses OpenCode's configured model, no separate API key |
| CLI command | `ocr` |
| Findings include | file path, line, severity, explanation, suggested correction |

Review a change:

```bash
ocr delegate preview          # staged + unstaged changes
ocr review --format json --output result.json
```

### Rollback

```bash
npm uninstall -g @alibaba-group/open-code-review
```

## OpenCode++ — excluded

| Field | Value |
|---|---|
| Repository | https://github.com/whut09/opencode-plusplus |
| Decision | **Not installed** |
| Reason | Windows-only; targets the OpenCode Desktop app, not the OpenCode CLI on Linux |
| Status | Documented as optional future integration in `docs/ai-harness/COMPATIBILITY.md` |

## Not installed (by design)

- No custom harness framework is created.
- No yt-dlp dependency or assumption.
- No second paid model provider.
- No global user preferences mixed into project config.
