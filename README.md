![Kinora](assets/brand/logotype.png)

Kinora is a private, local-first family tree workbench for Windows, macOS and
Linux. It keeps people, dates, places, sources, photographs and research
questions in one file that stays on your computer.

No account, no sync service, no cloud round-trip between you and your work.

![The Kinora start screen](assets/screenshots/app-welcome.png)

## What you can do

- **Keep several family trees.** The start screen holds a library of trees:
  create, rename, open or delete them without touching the others.
- **People and relationships.** Parents, partners and children linked in both
  directions, with alternate names, events and places.
- **Four charts.** Pedigree, descendants, hourglass and radial fan, with pan,
  zoom and a one-click fit.
- **A family timeline.** Every event in order, with places, sources and an
  "on this day" reminder.
- **Evidence that stays with the fact.** Sources, page numbers, reliability and
  notes attached to people and events.
- **A media library.** Photos, documents, audio and video linked to people; the
  originals stay in your own folders.
- **A research queue.** Open questions with priority, status and due notes, plus
  data-health checks that point at missing evidence.
- **Reports.** Family group sheets, pedigree, descendants, ahnentafel and
  statistics as Markdown or HTML, ready to print or share.
- **GEDCOM 5.5.1 and 7.0.18.** Import from Ancestry, MyHeritage, FamilySearch,
  Gramps, MacFamilyTree and other programs; export either generation.
- **Four interface languages.** English, German, Spanish and French, remembered
  with the tree.
- **Make it yours.** Light, dark or system theme, five palettes, any accent
  colour, four corner treatments, a collapsible sidebar, four interface fonts,
  three heading fonts, adjustable type, and quick animations you can switch off.
- **Autosave that never stops.** Write on every change, every few seconds, or
  when the window loses focus — chosen in Settings.
- **Keyboard-first.** A command palette on `Ctrl K`, `Ctrl N` for a person,
  `Ctrl S` to save.
- **Agent-ready.** A CLI, JSON-RPC and an MCP server over the same project format.

## Getting started

### Desktop

Download the archive for your platform from the project's releases page, unpack
it, and run `kinora-desktop`. The first screen lets you create a tree, open a
GEDCOM file, or look around a sample family.

### Browser

The same interface is published as a WebAssembly build. It keeps trees in the
browser's local storage until you download a `.kin` file. Use it to try Kinora
or to work on a computer where you cannot install software.

### From source

```sh
cargo run -p kinora-desktop -- path/to/tree.kin
```

The marketing site lives in `landing/` and is built with Vite:

```sh
cd landing
npm install
npm run dev
```

## Architecture

```
crates/
  kinora-core/      Domain model, charts, relationships, statistics, reports.
                    Pure Rust, no I/O. Shared by every binary.
  kinora-gedcom/    GEDCOM 5.5.1 and 7.0.18 parser and exporter.
  kinora-ui/        The whole interface in egui. One codebase for desktop and wasm.
  kinora-cli/       The `kinora` binary: CLI, JSON-RPC server and MCP server.
apps/
  desktop/          Native `kinora-desktop` binary (eframe + glow).
  web/              `kinora-web` compiled to WebAssembly for the browser.
landing/            The public site, built with Vite.
assets/             Fonts, brand files and the vendored Lucide icon set.
docs/               Architecture, protocol and file-format notes.
```

## The project file

A tree is a single portable JSON document with the `kinora/1` marker. It is
human-readable, diff-friendly and easy to back up: copy one file. See
[`docs/FORMAT.md`](docs/FORMAT.md).

## GEDCOM

- **Import:** GEDCOM 5.5.1 and 7.0.18, detected from `HEAD.GEDC.VERS`. People,
  families, events, names, places, sources, citations, notes, shared notes
  (`SNOTE`), and nested media files are mapped.
- **Export:** choose 5.5.1 or 7.0.18; 7.0.18 is the default. The 7.0.18 writer
  emits `GEDC.VERS 7.0.18`, a submitter record and shared notes, while 5.5.1
  keeps `FORM LINEAGE-LINKED` and inline notes. IDs are deterministic.
- **Round-trip tests** export the sample tree in both generations, import each
  file again, and compare counts, relationships, notes and the home person.

## Languages

The interface is translated into English, German, Spanish and French. The
choice lives in `ProjectSettings::language` and is also remembered globally for
the start screen. Names, places and notes are never translated.

## Automation

The same project is available without the interface:

```sh
cargo run -p kinora-cli -- info tree.kin
cargo run -p kinora-cli -- export tree.kin tree.ged --gedcom-version 7.0.18
cargo run -p kinora-cli -- rpc --project tree.kin
cargo run -p kinora-cli -- mcp --project tree.kin
```

The JSON-RPC methods and MCP tools are documented in
[`docs/PROTOCOL.md`](docs/PROTOCOL.md).

## Development

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The browser build:

```sh
cargo build --release --target wasm32-unknown-unknown -p kinora-web
wasm-bindgen --target web --no-typescript \
  --out-dir apps/web/dist/pkg --out-name kinora_web \
  target/wasm32-unknown-unknown/release/kinora_web.wasm
```

`scripts/build-web.sh` and `scripts/build-web.ps1` do the same on Linux/macOS
and Windows.

## License

MIT OR Apache-2.0. The bundled fonts are licensed under the SIL Open Font
License; the Lucide icons under the ISC license.
