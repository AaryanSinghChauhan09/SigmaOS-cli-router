# SigmaOS-cli-router

Command-routing model: command registry, argv resolution with prefix matching, flag/positional parsing, conflict detection, help generation.

## Status & Architecture
- **Maturity:** `Beta`
- **Provides:** `cli-router`, `command-registry`, `argv-resolver`, `cli-help`
- **Depends On:** None declared
- **Test Evidence:** 19 tests green; CLI e2e verified (demo ok=true, resolve with mixed flag forms)
- **Source Modules:** `src/lib.rs`, `src/main.rs`, `src/router.rs`

## Verification
```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
