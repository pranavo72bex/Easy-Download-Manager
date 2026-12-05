# Project skills

Skills Claude Code loads in this repository, and that EDM's free-model bots read
(`docs/ai-skills/`, `scripts/ai-context.py`). They are instructions for the AI, not part of
EDM: nothing here is built into or shipped with the app.

- `edm-design/`: EDM's own. Read first for any work on the window; it maps the skills below
  onto EDM's GPUI window and says which rules win.
- `better-interface/`, `better-ui/`, `better-typography/`, `better-colors/`, `better-layout/`,
  `better-accessibility/`, `better-writing/`, `better-motion/`, `interface-review/`: copied
  unchanged (less their `agents/` files) from github.com/jakubkrehel/skills at commit
  672ae44a (2026-11-18), MIT licence in `LICENSE-better-skills`. Written for web pages; read
  them through `edm-design`.
- `break/`, `afk/`, `upskill/`: from the same commit, the same way (2026-11-24). How they read
  for EDM:
  - `break`: its scenarios (`break/scenarios.md`) are the worst cases a window test covers.
    Its harness, a temporary web page looked at in a browser, is not EDM's: for EDM the harness
    is `crates/edm-gpui/src/window_tests/` and the layout sweep (four widths, two text sizes,
    German for long words, Hebrew for right to left).
  - `afk`: work done while the maintainer is away. Here the free-model bots in GitHub Actions
    do that unattended (`docs/testing.md`, "The bots"); they follow its method through
    `docs/ai-skills/improving.md`. In a session, its "push, open pull requests, merge only
    when asked" holds, and `CLAUDE.md`'s rules come first.
  - `upskill`: proposes skills, hooks and automations from past sessions, for a person to
    pick. A bot never runs it: what it would change (the workflows, the skills) is the bots'
    guardrails.
- `unslop/`: from github.com/heydamir/unslop at commit 620163ee (2026-11-27), by Damir
  Sokolovsky, CC BY 4.0 (`LICENSE-unslop`; keep the credit). Its markdown only: its
  `scripts/` (Node, for web pages), `agents/` and reference images were left out, so the
  image links in `references/refs.md` lead nowhere here. Written for web pages; read it
  through `edm-design`. For EDM its order of passes (spacing, color, icons, copy, type,
  layout, details, motion) and its list of tells (`references/signs.md`) are what apply;
  its hero visuals and landing-page advice do not fit a download manager's window.
- `ponytail/`, `ponytail-review/`, `ponytail-audit/`, `ponytail-debt/`: from
  github.com/dietrichgebert/ponytail at commit ebd8654c (2026-11-30), MIT licence in
  `LICENSE-ponytail`. Their `SKILL.md` files only. The plugin's hooks, status band, slash
  command files and benchmarks were left out, and so were `ponytail-help` (it describes
  that plugin's band, config file and auto-activation, none of which is installed here)
  and `ponytail-gain` (it prints the plugin's benchmark figures). How they read for EDM:
  - `ponytail`: the smallest complete change. Runs only when called; it is not on for every
    session. `CLAUDE.md`'s rules and the behaviour contract come first. Its
    `shortcut: <limit>, <when to upgrade>` comments go through the privacy check like any
    other comment.
  - `ponytail-review`, `ponytail-audit`: reports only, they change no code. Where a session
    is told to report findings with the review tool, that format wins over theirs.
  - `ponytail-debt`: lists `shortcut:` comments.
- Not taken from jakubkrehel/skills, though each was read and is clean: `explain-interface`
  (it fetches web pages and their stylesheets with `curl`), `build-design` (Figma),
  `state-machine` and `variant` (they render a component on a throwaway web page; EDM's window
  is not one).

### Taken 2026-12-06 (the maintainer: "implement these skill")

Each source was cloned and its owner checked: the repository is in the author's own account or
organisation, and for all but Cloudflare's the author's own site links to it (impeccable.style,
aihero.dev, aiforui.dev, cursor.com's marketplace page); the head commit is signed and valid on
GitHub (a signature covers the whole tree) except emilkowalski/skills', which signs nothing. Every
file read or scanned (no hidden character, no script, no line addressed to a model beyond two read
whole and allowed by SHA-256 in `scripts/ai-skills-check.py`), then every pinned file downloaded
again from GitHub's contents API at its commit and found byte-identical. Markdown and licence
texts only; each folder's `agents/`, scripts and data files were left out.

- `deslop/`, `thermo-nuclear-code-quality-review/`: from github.com/cursor/plugins at commit
  a19705b9 (`cursor-team-kit/skills/`), MIT, `LICENSE-cursor-team-kit`. `deslop` reads the branch's
  diff against main for what a model left in it (Rust here: comments that say what the line says,
  needless `unwrap`, `clone` and `#[allow]`, deep nesting, checks a trusted path does not need).
  `thermo-nuclear-code-quality-review` is a harsh structural review and a person's call; its
  1000-line rule is read against `crates/`. Both keep behaviour: the behaviour contract and
  `CLAUDE.md` come first, and a restructuring that moves what the window shows waits for the
  maintainer. Reports only unless asked to change.
- `create-verification-skill/`: from the same commit (`pstack/skills/`, by Lauren Tan), MIT,
  `LICENSE-pstack`; the canonical copy, not pstack's Claude Code variant (it only adds a pointer
  to an adapter page). It writes `.cursor/skills/verify-<app>/`: here that is
  `.claude/skills/verify-edm/`, and the generated skill is Markdown only, since this folder
  holds no helper script (`scripts/ai-skills-check.py`): the helpers it names stay in `scripts/`
  (`human-qa.py`, `ui-shot.py`, the control port). `maintain-verification-skill` was not asked
  for and is not taken.
- `grill-me/`, `grilling/`, `improve-codebase-architecture/`, `codebase-design/`,
  `domain-modeling/`: from github.com/mattpocock/skills at commit f72828b1, MIT,
  `LICENSE-mattpocock-skills`. `grill-me` calls `grilling`; `improve-codebase-architecture`
  calls `codebase-design` and, after a pick, `grilling` and `domain-modeling`. A person's
  session only: grilling waits for answers, which a bot never does (`CLAUDE.md`). Where they
  say `GLOSSARY.md` and `docs/adr/`, EDM's are `docs/decisions.md`, `docs/how-it-works.md` and
  `AGENTS.md`; `domain-modeling` would start a `GLOSSARY.md` and `docs/adr/`, which EDM does not
  have, so it makes none without the maintainer's word. The architecture report is an HTML file
  in the temp folder that loads Tailwind and Mermaid from two CDNs when opened: for EDM ask for
  one with no outside script (plain HTML and inline SVG).
- `migrate-oxlint-config/`: from github.com/cloudflare/oxlint-config at commit 4dd1bb82, Apache-2.0,
  `LICENSE-cloudflare-oxlint-config`. It moves a JavaScript or TypeScript project onto Cloudflare's
  Oxlint preset one rule per commit. EDM has no `package.json` and eight JavaScript files
  (`extension/`'s two, `bench/`'s six), so it applies when a lint for those is added
  (`docs/gaps.md`), not to the Rust.
- `emil-design-eng/`, `review-animations/`, `find-animation-opportunities/`, `animation-vocabulary/`,
  `animation-performance/`, `apple-design/`, `gestures/`: from github.com/emilkowalski/skills at
  commit f2a50de0, MIT, `LICENSE-emilkowalski-skills`. Written for web pages (CSS, React, Motion);
  read them through `edm-design`, with `better-motion`: their numbers (durations, easing,
  press scale, frequency rules) and their lists of mistakes apply, their code does not. Not taken:
  `animate`, `choreograph` and `animate-expo` (write web or Expo animation code), `ask-emil` (it
  routes to the skills not taken), `learn-taste` (it reads past session transcripts),
  `improve-animations` and `break-ui` (each holds a hidden zero-width character, as a code fence's
  wrapper and as a test string; the check refuses those), `remove-animations`, `fix-layout-shift`
  (a browser script), `mobile-native` and `write-swift` (Expo and Swift), `pick-ui-library`,
  `ask-sonner`, `prototype` (web libraries and throwaway web pages).
- `impeccable/`: from github.com/pbakaus/impeccable at commit fd00b34e (`plugin/skills/impeccable/`,
  version 4.13.1), Apache-2.0, `LICENSE-impeccable` and `LICENSE-impeccable-NOTICE`. `SKILL.md` and
  the 22 playbooks that stand alone: audit, critique (and its rubric), polish, typeset, layout,
  clarify, adapt, harden, distill, quieter, colorize, onboard, optimize, extract, shape, the Android
  and native notes, the operate mode and the craft floor. Its launcher (`scripts/impeccable`) is a
  binary downloaded on first run, with a sign-in, a telemetry choice and a hook that writes into
  settings: none of that is here (gaps row H39: no fetched program, no outside server), so Setup's
  first step fails and the skill's own "launcher unavailable" path holds: read `docs/ui-design.md`
  and `.claude/skills/edm-design/SKILL.md` where it says PRODUCT.md and DESIGN.md. Not taken:
  `live`, `generate`, `hooks`, `doctor`, `init`, `document` and `foundations` (they run the
  launcher or write web project files), `new-work*`, `craft`, `visualize` and the persuade and
  read modes (landing pages), `bolder`, `delight` and `overdrive` (the window's look is the
  contract's), `animate` (Emil's skills cover motion), `ios`, `routing` and `degraded/`. Call one
  command by name (`critique`, `audit`, `polish`); its menu for a bare call is not here.
- Better interface skills (github.com/jakubkrehel/skills): already here, above.

## Checked, every time

`UPSTREAM.tsv` names every file copied in from outside, with its SHA-256 at the commit above.
`scripts/ai-skills-check.py` (a CI job, and run before any bot reads these) fails when one of
them changes, when a file appears inside a copied skill's folder that the list does not name,
or when any file here holds a hidden or direction-changing character, a line written to steer
a model, or anything executable. No bot may edit this folder.

To update them: copy the folders again from a newer commit (never the `agents/` files), read
the diff in full, write the new SHA-256s into `UPSTREAM.tsv`, and change the commit named
above.
