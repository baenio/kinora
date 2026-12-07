# Architecture

Kinora is one Rust workspace with a deliberately small dependency graph. The same
domain model, GEDCOM engine and interface code are shared by the native desktop app,
the browser build and the agent-facing binaries.

```
apps/desktop ─┐
apps/web ─────┼──> kinora-ui ──> kinora-core
kinora-cli ───┘         └─────> kinora-gedcom ──> kinora-core
```

No layer below `kinora-ui` knows about a window, a filesystem or a transport.

## Crates

### `kinora-core`

Pure data and pure functions.

- `person.rs`, `family.rs`, `event.rs`, `place.rs`, `source.rs`, `media.rs`,
  `research.rs` — the records.
- `project.rs` — the document, identifiers, relationship helpers, merge and
  validation.
- `date.rs` — free-form genealogy dates with structured parts and original text.
- `relation.rs` — kinship labels (parent, cousin, in-law, step, …).
- `charts.rs` — pedigree, descendant, hourglass and fan layout.
- `stats.rs` — counts, surnames, decades, completeness, generations.
- `reports.rs` — Markdown and self-contained HTML reports.
- `demo.rs` — the fictional Lindqvist sample tree.
- `id.rs` — deterministic sequential IDs and civil time helpers.

IDs are human-readable and stable (`P1`, `F2`, `E3`, `L4`, `S5`, `M6`, `T7`) so they
work equally well in a spreadsheet, a shell and an LLM prompt.

### `kinora-gedcom`

A hand-written GEDCOM 5.5.1 tokenizer, arena parser and exporter. The parser keeps
the original text of every date, resolves source and media cross-references in two
passes, and normalises places into the project gazetteer. The exporter writes
deterministic records and preserves Kinora-specific metadata under `_KINORA_*` tags.

### `kinora-ui`

A single egui application. It is compiled by `apps/desktop` with eframe's native
glow backend and by `apps/web` with eframe's WebGL backend.

- `app.rs` — shell, panels, navigation, command palette, shortcuts, status bar,
  history and autosave.
- `theme.rs` — design system: warm paper/forest palette, Source Sans 3 and Source
  Serif 4, light/dark visuals, chart colours.
- `widgets.rs` — cards, pills, avatars, painted icons, chart primitives.
- `platform.rs` — the only platform boundary. Native uses tinyfiledialogs and the
  OS data directory; wasm uses JavaScript helpers for file pickers, downloads and
  `localStorage`.
- `views/` — Home, People, Person, Charts, Timeline, Places, Sources, Media,
  Research, Reports, Statistics, Settings.
- `forms.rs` — modal editors that work on drafts and only mutate the project on
  explicit save.

The UI never blocks on a network request. Native file dialogs are synchronous; the
browser file picker is asynchronous and polled by the app loop.

**Undo**: before each deliberate mutation the app pushes a clone of the project onto
a bounded history stack. Text edits take a checkpoint when the field gains focus, so
one undo restores the field as a whole.

**Autosave**: after three seconds of pending changes the serialized project is written
to the platform autosave location. Explicit saves write the chosen `.kin` file. Closing
the app also writes the autosave document.

**Responsive shell**: the right inspector is hidden below 1120 logical pixels. The
top bar switches from a full search field to a search button below 1240. The sidebar
and central content resize fluidly; charts scale and pan.

### `kinora-cli`

The `kinora` binary. It contains:

- `main.rs` — clap command definitions and human-readable output.
- `session.rs` — a shared stateful session with all read/write operations.
- `rpc.rs` — newline-delimited JSON-RPC 2.0.
- `mcp.rs` — Model Context Protocol tools, resources and lifecycle.

All three interfaces call the same `Session`, so a person added through MCP is
identical to one added through the CLI.

## Charts

Layouts are computed in `kinora-core/src/charts.rs` and painted in
`kinora-ui/src/views/charts.rs`.

- **Pedigree** — recursive ancestor tree measured by subtree height, laid out left to
  right. Parents are ordered father/mother where known.
- **Descendants** — recursive descendant tree measured by subtree width, laid out top
  to bottom, with spouses shown on the node.
- **Hourglass** — the ancestor and descendant trees are built separately, aligned on
  the root's centre line and merged.
- **Fan** — ancestors are placed in angular slices over half a circle. Each wedge
  stores inner and outer radii, so the UI can paint annular sectors and labels.

The UI keeps pan and zoom in `ChartState`, fits the layout to the viewport when asked,
and hit-tests screen rectangles for selection.

## Browser build

`apps/web` exposes a `#[wasm_bindgen]` handle around `eframe::WebRunner`. `index.html`
loads the generated module, starts the runner on a full-screen canvas, and installs
small JavaScript helpers:

- `kinora_open_text()` opens a file picker and stores `{name, text}` for Rust to poll.
- `kinora_save_text(name, text)` downloads a Blob.
- `kinora_storage_get/set` wrap `localStorage`.

`web-time` supplies `Instant`, and `kinora-core` uses `js_sys::Date` for wall-clock
time on wasm, so the same undo, autosave and toast code runs in both targets.

## Testing

- Unit tests cover date parsing, relationship labels, chart depth and merge repair.
- `crates/kinora-core/tests/smoke.rs` builds the full sample tree, validates it,
  round-trips it through JSON and builds all four charts.
- `crates/kinora-gedcom/tests/roundtrip.rs` parses a fixture, exports the sample tree
  and imports it again, checking counts, identity and relationships.
- CI additionally builds the wasm target and the native binary.

## Design decisions

**One document, not a database.** A family tree is small (tens of thousands of people
at most) and benefits enormously from being readable, diffable and copyable. A single
JSON document makes the CLI, MCP server and browser storage trivial and keeps the
whole project portable. Writes are atomic enough for a desktop app; backups are the
user's filesystem's job.

**No cloud.** There is no backend, no account system and no sync. That is a feature,
not an omission.

**Agent surfaces are first-class.** The CLI and MCP server are not an afterthought
bolted onto the UI; they operate on the same session and project types. Stable IDs and
structured JSON make the tree a reliable target for automation.

**One UI, two targets.** Sharing the interface avoids the usual divergence between a
desktop app and a “web version”. The browser build is the same Rust code, not a
reimplementation.
