@AGENTS.md

## Checks

- App: `npm test --prefix app`, `npm run build --prefix app`
- Relay: `npm test --prefix relay`
- Rust: `cargo fmt --all --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `cargo test --locked --workspace`
