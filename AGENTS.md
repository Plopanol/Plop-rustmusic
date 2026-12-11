# Repository Guidelines

## Project Structure

RustMusic is a native desktop music player written in Rust, with its interface built on karbon-ui. The Cargo project sits at the repository root. Distribution manifests live in `packaging/`.

In `src/`, keep audio engine logic in `core/`, engine operations called by the interface in `commands/` (organized by domain), and SQLite queries in `repository/`. The interface follows a model / controller / mapper split: state and messages in `models/`, message handling and loading in `controller/`, and template data in `mapper/`. Templates (`.ui`) live in `ui/templates/`, styles and images in `ui/assets/`, and translations in `ui/translations/`. Versioned SQL migrations live in `SQL/`.

## Build, Test, and Development Commands

Install stable Rust, CMake, and the platform dependencies listed in `README.md`. Run these commands from the repository root.

- `cargo run` launches the app in development mode.
- `cargo build --release` builds the binary in `target/release/`.
- `cargo check` checks the project.
- `cargo test` runs the tests.
- `tools\livrable.bat` builds the Windows release (and the NSIS installer when `cargo-packager` is installed).

## Coding Style and Naming

Use four-space Rust indentation and run `cargo fmt` on the files you change. Run `cargo clippy` and fix new warnings. Propagate errors with `?` where possible.

Use `t("key")` for user-facing text and update every JSON file in `ui/translations/`.

## Testing Guidelines

Put Rust unit tests in colocated `#[cfg(test)]` modules and name them for the behavior they verify in `snake_case`. Use `#[tokio::test]` for async cases. Audio fixtures live in `tests/fixtures/`. Manually verify UI changes on Windows and Linux, and macOS when available. For playback changes, exercise standard and high-resolution FLAC, stereo DSD64, and unusual metadata.

## Commits and Pull Requests

Prefer short French commit subjects with a domain prefix, such as `Bibliothèque : ajoute le filtre « Sans pochette »`. Keep commits focused. Open a discussion issue before major features or refactors. Branch from `main`, target `main`, enable maintainer edits, and explain the motivation and validation in the PR. Link relevant issues and include screenshots when they help review UI changes.

## Shared maintenance memory

When a blocker prevents progress or verification, record it in `../_modele-projet/memory/` and update `../_modele-projet/memory/INDEX.md` using `../_modele-projet/skills/capitaliser-lecon/SKILL.md`, even while the blocker remains unresolved.
