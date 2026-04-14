---
name: rust-chapter-generation
description: When and how to generate Rust learning chapter HTML pages — design spec, triggers, structure
type: project
---

After every major concept block taught (ownership, traits, enums, lifetimes, etc.), regenerate or append to the chapter HTML at `learn-rust/docs/chapter-XX.html`. Update `lesson-plan.html` progress bar and chapter status at the same time.

## Design spec (locked — do not deviate)

**Theme:** Pure black, minimal. Typography-first. No fills, no shadows, no gradients.

**Palette:**
- `--bg: #1A1A1A` — body background (dark grey, not pure black)
- `--surface: #202020` — subtle surface (code tops, etc.)
- `--border: #2A2A2A` — all borders, dividers
- `--text: #E8E8E8` — primary text
- `--muted: #555555` — secondary text, labels, numbers
- `--coral: #E06B69` — accent (active states, insight labels, links, eyebrow)
- `--green: #4ADE80` — success / complete states
- `--font: 'Inter'` — body
- `--mono: 'JetBrains Mono'` — code, labels, numbers

**Code highlighting:** `highlight.js` with `github-dark` theme. Background overridden to `#0D0D0D`.

## Layout

- Two-column: 220px sidebar (sticky) + main content (max-width 740px, padding 64px)
- Sidebar: thin right border, minimal link list, `border-left` indicator on active (2px coral), no hover fills
- Single `1px` coral progress bar fixed at top of viewport

## Components

**Concept sections** — `scroll-margin-top: 40px`, h2 with small monospace `.num` prefix, body text at `#AAAAAA`

**Insight box** — left border only (`border-left: 2px solid var(--coral)`), no background fill. Label in monospace uppercase. List items with `–` dash prefix.

**Code block** — thin 1px border, `#0D0D0D` background, filename + lang in header row. No coloured label fills.

**Error box** — same left-border pattern, `#E06C75` border + label. Transparent code background.

**Success box** — same pattern, `#4ADE80` border + label.

**Compare grid** — 2-col grid, each box border + monospace label row (`bad` = red, `good` = green). No filled backgrounds.

**Inline code** — `color: var(--coral)`, `background: #151515`, `border: 1px solid var(--border)`.

## lesson-plan.html design

- Same dark palette
- Header: `border-bottom: 1px solid var(--border)`, progress bar as a `2px` line (not a tall bar)
- Chapter rows: grid `36px 1fr auto`, `border-bottom: 1px solid var(--border)` between rows, no card backgrounds
- Status indicators: monospace text only (`▶ next`, `locked`) — done chapters show no status text, the green chapter number is sufficient. No pill backgrounds.
- Tags: monospace, 1px border, no fills. Done tags use `var(--green)` text + `#1a3a26` border.
- Profile: grid of cells separated by `1px var(--border)` gaps, no rounded outer radius styling

## Trigger rules

- After 3+ concepts taught in a session: generate/update the chapter HTML.
- At session end or on explicit request: update `lesson-plan.html` progress bar and chapter statuses.
- At session start: read `lesson-plan.md` to find next chapter and resume.
- Each new chapter: increment `chapter-XX.html` filename and link from `lesson-plan.html`.
