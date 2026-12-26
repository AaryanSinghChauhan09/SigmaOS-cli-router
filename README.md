# SigmaOS-cli-router

Command-routing model for SigmaOS CLIs — register command metadata,
resolve argv against it, detect conflicts, and render help.

- **Category:** Developer Tools
- **Engine:** cli-router
- **Tier:** 2
- **Language:** Rust
- **Provides:** command registry, argv resolver, help generator

## What it does

- **`CliRouter`** — `BTreeMap` command registry keyed by name; commands
  carry summary, group, usage, flag specs, and positional specs.
- **`resolve(argv)`** — exact command match plus **unambiguous prefix
  matching** (`bui` → error listing candidates; `sta` → `status`);
  returns an `Invocation` with ordered positionals and a flag map.
- **Full flag parsing** — `--long`, `--long=value`, `-s` shorts,
  clustered shorts (`-rv`), value options (`-j 8`, `-j8`, `--jobs=8`),
  `--` end-of-flags; duplicate/unknown/missing-value flags rejected.
- **Registration safety** — duplicate commands, duplicate flag names,
  and duplicate short aliases rejected; conflicts recorded for
  diagnostics.
- **Help** — grouped `help()` listing and per-command `command_help()`
  with arguments/flags sections.
- Typed `RouterError` (10 variants) — fail-fast, no silent mis-routing.

## CLI

```sh
sigmaos-cli-router demo                 # resolve a battery of sample argv
sigmaos-cli-router list [group]         # grouped command listing
sigmaos-cli-router help <cmd>           # detailed command help
sigmaos-cli-router resolve <argv...>    # resolve argv, print Invocation
```

## Honest limits

Routing/parsing model only — it does not execute commands; callers map
`Invocation` onto handlers. No shell completion generation, no config
file loading, no subcommand nesting beyond one level.

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
