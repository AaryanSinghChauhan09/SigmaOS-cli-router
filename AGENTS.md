# AGENTS — SigmaOS-cli-router

- Read `.agents/skills/sigmaos-cli-router-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
- Maintain `#![forbid(unsafe_code)]`, `GPL-3.0-or-later`, SigmaOS identity only, single `main` branch, and zero hardcoded secrets.
- Run `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo build`, and `cargo test` (or `bash -n` for shell scripts) before committing.

## Debian / Mint Track (Stability & Packaging)

- [ ] Signed .deb publish into trixie-sigmaos via SigmaOS-pkgs-deb/scripts/publish-deb.sh
- [ ] Installed-system verification on clean trixie: apt install sigmaos-cli-router
- [ ] Output byte-identical to Debian reference implementation on trixie

Maintenance & R&D (Debian-like stability):

- Track Debian stable releases and backport safe semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every flag/option vs. Debian reference behavior.
- Regression watch: run differential tests on every Debian point release in CI; record results in wiki/Regression-matrix.md.
