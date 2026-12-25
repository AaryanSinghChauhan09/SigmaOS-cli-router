# SigmaOS-cli-router — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-cli-router` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Command-routing model — registry, argv resolution, prefix matching, conflict detection, help generation
- **Working State**: Working — CLI verified end-to-end
- **Declared Maturity**: Beta
- **Test Evidence**: 19 tests green (exact/prefix/ambiguous resolution, flag forms `--x`/`--x=v`/`-s`/clusters/`--`, required-arg + unknown-flag + duplicate-flag rejection, registration conflicts, grouped help); e2e `demo` asserts 6 expected ok/error outcomes → ok=true; `resolve build --jobs=8 -rv x86_64` parses all forms.
- **Next Milestone**: shell-completion generation, nested subcommands, config-file command sources, serde serialization of Invocation
- **CI Workflows**: scaffold workflows present; candidate for `cargo test` matrix
- **Git State**: Local commit; GitHub repo creation pending (rate limit)

## 2. What's implemented

`router.rs` (`CommandSpec`/`FlagSpec`/`PositionalSpec` metadata; `CliRouter` register/resolve/list/help/command_help/conflicts; `Invocation`; 10-variant `RouterError`) · CLI `demo`/`list`/`help`/`resolve`.

## 3. Architecture

Single mechanism-only module over the fleet `ComponentLifecycle` scaffold; no deps beyond thiserror; deterministic, no I/O.

## 4. Honest limits & scope split

Parsing/routing only — execution is the caller's job. Distinct from argument-parsing crates: this owns multi-command routing, prefix disambiguation, and help rendering as a reusable model.
