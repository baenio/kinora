# Contributing to Kinora

Thank you for helping. Kinora is a small, focused project: a local-first genealogy
workbench in pure Rust, with one interface shared by desktop and the browser.

## Set up

```sh
rustup toolchain install stable --component rustfmt clippy --target wasm32-unknown-unknown
cargo test --workspace
cargo run -p kinora-desktop
```

For the browser build use `scripts/build-web.ps1` (Windows) or
`scripts/build-web.sh` (macOS/Linux). For the website, run `npm install` and
`npm run dev` in `landing/`; `npm run build` produces `landing/dist`. It downloads the matching `wasm-bindgen` CLI
into `target/tools/`; nothing is committed.

## Before opening a pull request

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash scripts/build-web.sh     # mac/Linux; use the .ps1 on Windows
```

CI runs the same checks.

## What goes where

| Change | Crate |
|---|---|
| Domain record, relationship, chart maths, statistics, report | `crates/kinora-core` |
| GEDCOM field or structure | `crates/kinora-gedcom` |
| Screen, widget, theme, keyboard, platform | `crates/kinora-ui` |
| Command, JSON-RPC method, MCP tool | `crates/kinora-cli` |
| Native entry point or window options | `apps/desktop` |
| Browser shell and wasm entry point | `apps/web` |
| Marketing copy and layout | `landing` |

Keep `kinora-core` free of I/O, filesystem and UI dependencies. Keep the platform
boundary in `crates/kinora-ui/src/platform.rs`.

## Conventions

- Run `cargo fmt`; the repository uses the default rustfmt configuration.
- Name things after the domain: `Person`, `Family`, `Event`, `Place`, `Source`,
  `Citation`, `Project`.
- User-facing strings are sentence case, not title case, except proper nouns.
- Empty states offer one clear next action.
- Dates accept free text and preserve it; never throw away what a researcher typed.
- New persisted fields need a `#[serde(default)]` and a note in `docs/FORMAT.md`.
- New agent methods must be added to the session, the CLI/RPC dispatcher and the MCP
  tool list (and documented in `docs/PROTOCOL.md`).
- Keep the sample project plausible: real-looking dates, places and sources, no real
  living people.

## Tests

- Add a unit test for parsing or relationship logic.
- Add or extend a round-trip test when changing the file format or GEDCOM.
- UI changes should be checked at 900×600, 1440×900 and in the browser build.

## Commits and issues

Small, focused commits with an imperative subject are preferred
(`Add fan chart click-to-open`). Bug reports are most useful with: operating system,
Kinora version, the relevant part of the `.kin` file (redact living people) and steps
to reproduce.

## License

By contributing you agree that your work is licensed under MIT OR Apache-2.0, the same
terms as the project.
