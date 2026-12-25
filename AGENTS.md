# AGENTS — SigmaOS-cli-router

- Read `.agents/skills/sigmaos-cli-router-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
- Maintain `#![forbid(unsafe_code)]`, `GPL-3.0-or-later`, SigmaOS identity only, single `main` branch, and zero hardcoded secrets.
- Run `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo build`, and `cargo test` (or `bash -n` for shell scripts) before committing.
