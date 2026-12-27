# Repository Guidelines

## Project Structure & Module Organization

Cadria Item Shop is a Rust game companion for displaying an external overlay, recognizing items on the game screen, sending keyboard and mouse input, and running workflows around event schedules. The repository is at its initial setup stage. When creating the Cargo project, use `src/main.rs` for the entry point and keep reusable logic in `src/lib.rs` and focused modules. Suggested modules include `src/overlay/`, `src/recognition/`, `src/input/`, and `src/scheduler/`. Keep integration tests in `tests/` and sample images or configuration in `assets/` or test fixtures in `tests/fixtures/`.

## Build, Test, and Development Commands

Once `Cargo.toml` exists, use these commands from the repository root:

- `cargo run` builds and launches the application locally.
- `cargo build --release` produces an optimized executable in `target/release/`.
- `cargo test` runs unit and integration tests.
- `cargo fmt --check` checks Rust formatting.
- `cargo clippy --all-targets -- -D warnings` checks for common mistakes across targets.

## Coding Style & Naming Conventions

Use `rustfmt` defaults, including four-space indentation. Name modules, functions, and variables in `snake_case`, types and traits in `PascalCase`, and constants in `SCREAMING_SNAKE_CASE`. Keep platform-specific screen capture and input code behind small interfaces so recognition and scheduling logic can be tested independently.

## Testing Guidelines

Place unit tests in `#[cfg(test)]` modules near the code they cover. Name tests for the behavior they verify, such as `recognizes_item_from_fixture`. Use saved fixtures and simulated input for automated tests. Keep live game interaction out of the default test suite. No coverage threshold is established yet.

## Commit & Pull Request Guidelines

There is no commit history yet. Use short, imperative commit subjects such as `Add item recognition interface`. In pull requests, describe the change, list verification commands, link relevant issues, and include screenshots for overlay changes when useful. Note any manual game testing and its limitations.
