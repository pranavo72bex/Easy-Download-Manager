# agentmemory — persistent project memory

Persistent memory for AI coding agents. Captures session and tool events,
recalls project history across sessions, and stores memories outside this
repository (`$HOME/.local/share/agentmemory`).

Requires the AgentMemory server running:

```bash
agentmemory
```

Health check:

```bash
curl -fsS http://localhost:3111/agentmemory/livez
```

## Slash commands (when the OpenCode plugin is loaded)

- `/recall <query>` — search project memory for relevant past context
- `/remember <content>` — save a fact or decision to project memory

## MCP tools (wired in `opencode.json`)

The `agentmemory` MCP server provides `memory_recall`, `memory_smart_search`,
`memory_remember`, and related tools over stdio.

## Rules

- Data stays outside the repo; nothing is committed to Git.
- No credentials in memory; `AGENTMEMORY_SECRET` is read from the environment.
- Local-first: keyword (BM25) recall works with no API key.
