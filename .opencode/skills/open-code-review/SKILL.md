# open-code-review — structured code review

Automated code review via the `ocr` CLI (Alibaba Open Code Review, v1.14.9).
Runs in **delegation mode**: uses OpenCode's configured model, no separate API
key, no paid provider.

## Install (already done globally)

```bash
npm install -g @alibaba-group/open-code-review
```

## Usage

Review staged + unstaged changes (delegation mode, host agent's model):

```bash
ocr delegate preview
```

Review a specific file:

```bash
ocr delegate rule crates/edm-core/src/download.rs
```

Save structured results:

```bash
ocr review --format json --output result.json
```

## Output findings include

- File path
- Relevant line
- Severity
- Explanation
- Suggested correction

## Rules

- Read-only: never modifies source.
- No yt-dlp assumptions.
- Complements `cargo clippy` and `cargo xtask layers`; does not replace them.
