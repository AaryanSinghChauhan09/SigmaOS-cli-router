// SPDX-License-Identifier: GPL-3.0-or-later
//! Command-routing model: register command metadata, resolve argv
//! against it, detect conflicts, and render help/listings.

use std::collections::BTreeMap;
use std::fmt;

/// Errors from router operations. Fail-fast: bad registrations and
/// unresolvable argv are rejected, never silently mis-routed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouterError {
    /// Command name already registered.
    DuplicateCommand(String),
    /// Flag/positional name collides within one command.
    DuplicateArg {
        /// Command the arg belongs to.
        command: String,
        /// Offending arg name.
        arg: String,
    },
    /// argv could not be resolved to a command.
    NoMatch(String),
    /// Prefix matched multiple commands.
    Ambiguous {
        /// The prefix typed.
        prefix: String,
        /// Candidate command names.
        candidates: Vec<String>,
    },
    /// A required argument was missing.
    MissingArg {
        /// Command name.
        command: String,
        /// Argument name.
        arg: String,
    },
    /// An unknown flag was passed.
    UnknownFlag {
        /// Command name.
        command: String,
        /// Flag as typed.
        flag: String,
    },
    /// A flag appeared more than once where `multiple` is false.
    DuplicateFlag {
        /// Command name.
        command: String,
        /// Flag name.
        flag: String,
    },
    /// A positional argument received a value but takes none, or vice versa.
    BadValue {
        /// Human-readable detail.
        detail: String,
    },
}

impl fmt::Display for RouterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateCommand(c) => write!(f, "duplicate command: {c}"),
            Self::DuplicateArg { command, arg } => {
                write!(f, "duplicate arg {arg:?} in command {command:?}")
            }
            Self::NoMatch(a) => write!(f, "no command matches {a:?}"),
            Self::Ambiguous { prefix, candidates } => {
                write!(f, "ambiguous prefix {prefix:?}: {}", candidates.join(", "))
            }
            Self::MissingArg { command, arg } => {
                write!(f, "command {command:?} missing required arg {arg:?}")
            }
            Self::UnknownFlag { command, flag } => {
                write!(f, "command {command:?} has no flag {flag:?}")
            }
            Self::DuplicateFlag { command, flag } => {
                write!(f, "command {command:?} flag {flag:?} given twice")
            }
            Self::BadValue { detail } => write!(f, "bad value: {detail}"),
        }
    }
}

impl std::error::Error for RouterError {}

/// A named flag (`--verbose`, `-v`) or option (`--output FILE`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlagSpec {
    /// Canonical long name without dashes (e.g. `output`).
    pub name: String,
    /// Short alias character (e.g. `o`), if any.
    pub short: Option<char>,
    /// Whether the flag consumes a following value.
    pub takes_value: bool,
    /// Help text.
    pub help: String,
    /// Whether the flag may be repeated.
    pub multiple: bool,
}

impl FlagSpec {
    /// Boolean flag shorthand.
    pub fn flag(name: &str, short: Option<char>, help: &str) -> Self {
        Self {
            name: name.to_string(),
            short,
            takes_value: false,
            help: help.to_string(),
            multiple: false,
        }
    }

    /// Value-taking option shorthand.
    pub fn option(name: &str, short: Option<char>, help: &str) -> Self {
        Self {
            name: name.to_string(),
            short,
            takes_value: true,
            help: help.to_string(),
            multiple: false,
        }
    }
}

/// A positional argument slot, filled left-to-right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionalSpec {
    /// Argument name shown in usage/help.
    pub name: String,
    /// Whether the slot must be filled.
    pub required: bool,
    /// Help text.
    pub help: String,
}

/// Command metadata registered with the router.
#[derive(Debug, Clone)]
pub struct CommandSpec {
    /// Command name as typed (argv[0] equivalent).
    pub name: String,
    /// One-line summary for listings.
    pub summary: String,
    /// Grouping label for `list --group` output.
    pub group: String,
    /// Full usage string (e.g. `tool run <file> [--json]`).
    pub usage: String,
    /// Flags/options accepted after the command name.
    pub flags: Vec<FlagSpec>,
    /// Positional argument slots.
    pub positionals: Vec<PositionalSpec>,
}

impl CommandSpec {
    /// Minimal command: name + summary + usage, no args.
    pub fn new(name: &str, summary: &str, usage: &str) -> Self {
        Self {
            name: name.to_string(),
            summary: summary.to_string(),
            group: String::new(),
            usage: usage.to_string(),
            flags: Vec::new(),
            positionals: Vec::new(),
        }
    }

    /// Builder: set group.
    pub fn group(mut self, group: &str) -> Self {
        self.group = group.to_string();
        self
    }

    /// Builder: add a flag.
    pub fn flag(mut self, spec: FlagSpec) -> Self {
        self.flags.push(spec);
        self
    }

    /// Builder: add a positional.
    pub fn positional(mut self, spec: PositionalSpec) -> Self {
        self.positionals.push(spec);
        self
    }
}

/// A successfully resolved invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invocation {
    /// Matched command name.
    pub command: String,
    /// Positional values in spec order.
    pub positionals: Vec<String>,
    /// Flag name → values (empty vec for boolean flags).
    pub flags: BTreeMap<String, Vec<String>>,
}

/// The router: command registry + argv resolver.
#[derive(Debug, Default)]
pub struct CliRouter {
    commands: BTreeMap<String, CommandSpec>,
    /// Recorded registration conflicts for inspection.
    conflicts: Vec<String>,
}

impl CliRouter {
    /// Empty router.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a command. Rejects duplicates and intra-command arg
    /// collisions; on arg collision the command is not registered and
    /// the conflict is recorded.
    pub fn register(&mut self, spec: CommandSpec) -> Result<(), RouterError> {
        if self.commands.contains_key(&spec.name) {
            return Err(RouterError::DuplicateCommand(spec.name));
        }
        let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        let mut seen_shorts: std::collections::BTreeSet<char> = std::collections::BTreeSet::new();
        for f in &spec.flags {
            if !seen.insert(f.name.as_str()) {
                self.conflicts
                    .push(format!("{}: duplicate flag {:?}", spec.name, f.name));
                return Err(RouterError::DuplicateArg {
                    command: spec.name.clone(),
                    arg: f.name.clone(),
                });
            }
            if let Some(s) = f.short {
                if !seen_shorts.insert(s) {
                    self.conflicts
                        .push(format!("{}: duplicate short flag -{s}", spec.name));
                    return Err(RouterError::DuplicateArg {
                        command: spec.name.clone(),
                        arg: format!("-{s}"),
                    });
                }
            }
        }
        for p in &spec.positionals {
            if !seen.insert(p.name.as_str()) {
                return Err(RouterError::DuplicateArg {
                    command: spec.name.clone(),
                    arg: p.name.clone(),
                });
            }
        }
        self.commands.insert(spec.name.clone(), spec);
        Ok(())
    }

    /// Resolve argv (including the command word at index 0) into an
    /// [`Invocation`]. Supports unambiguous prefix matching of the
    /// command word.
    pub fn resolve(&self, argv: &[String]) -> Result<Invocation, RouterError> {
        let Some(word) = argv.first() else {
            return Err(RouterError::NoMatch(String::new()));
        };
        let spec = match self.commands.get(word.as_str()) {
            Some(s) => s.clone(),
            None => {
                let cands: Vec<String> = self
                    .commands
                    .keys()
                    .filter(|k| k.starts_with(word.as_str()))
                    .cloned()
                    .collect();
                match cands.len() {
                    0 => return Err(RouterError::NoMatch(word.clone())),
                    1 => self.commands[&cands[0]].clone(),
                    _ => {
                        return Err(RouterError::Ambiguous {
                            prefix: word.clone(),
                            candidates: cands,
                        })
                    }
                }
            }
        };
        self.parse_args(&spec, &argv[1..])
    }

    fn parse_args(&self, spec: &CommandSpec, args: &[String]) -> Result<Invocation, RouterError> {
        let mut positionals: Vec<String> = Vec::new();
        let mut flags: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut i = 0usize;
        let mut positional_idx = 0usize;

        let flag_by_name = |name: &str| spec.flags.iter().find(|f| f.name == name);
        let flag_by_short = |c: char| spec.flags.iter().find(|f| f.short == Some(c));

        while i < args.len() {
            let arg = &args[i];
            if let Some(long) = arg.strip_prefix("--") {
                if long.is_empty() {
                    // `--` ends flag parsing; rest are positionals.
                    i += 1;
                    while i < args.len() {
                        positionals.push(args[i].clone());
                        i += 1;
                    }
                    break;
                }
                // Support --name=value
                let (name, inline_val) = match long.split_once('=') {
                    Some((n, v)) => (n, Some(v.to_string())),
                    None => (long, None),
                };
                let Some(f) = flag_by_name(name) else {
                    return Err(RouterError::UnknownFlag {
                        command: spec.name.clone(),
                        flag: format!("--{name}"),
                    });
                };
                let entry = flags.entry(f.name.clone()).or_default();
                if !entry.is_empty() && !f.multiple {
                    return Err(RouterError::DuplicateFlag {
                        command: spec.name.clone(),
                        flag: f.name.clone(),
                    });
                }
                if f.takes_value {
                    let val = match inline_val {
                        Some(v) => v,
                        None => {
                            i += 1;
                            if i >= args.len() {
                                return Err(RouterError::BadValue {
                                    detail: format!("--{} requires a value", f.name),
                                });
                            }
                            args[i].clone()
                        }
                    };
                    entry.push(val);
                } else {
                    if inline_val.is_some() {
                        return Err(RouterError::BadValue {
                            detail: format!("--{} takes no value", f.name),
                        });
                    }
                    entry.push(String::new());
                }
            } else if arg.starts_with('-') && arg.len() > 1 {
                // Short flag cluster: each char is a flag; last may take value.
                let chars: Vec<char> = arg[1..].chars().collect();
                let mut j = 0usize;
                while j < chars.len() {
                    let c = chars[j];
                    let Some(f) = flag_by_short(c) else {
                        return Err(RouterError::UnknownFlag {
                            command: spec.name.clone(),
                            flag: format!("-{c}"),
                        });
                    };
                    let entry = flags.entry(f.name.clone()).or_default();
                    if !entry.is_empty() && !f.multiple {
                        return Err(RouterError::DuplicateFlag {
                            command: spec.name.clone(),
                            flag: f.name.clone(),
                        });
                    }
                    if f.takes_value {
                        // Rest of cluster is the value, else next arg.
                        let rest: String = chars[j + 1..].iter().collect();
                        if !rest.is_empty() {
                            entry.push(rest);
                            j = chars.len();
                        } else {
                            i += 1;
                            if i >= args.len() {
                                return Err(RouterError::BadValue {
                                    detail: format!("-{c} requires a value"),
                                });
                            }
                            entry.push(args[i].clone());
                            j = chars.len();
                        }
                    } else {
                        entry.push(String::new());
                    }
                    j += 1;
                }
            } else {
                if positional_idx < spec.positionals.len() {
                    positionals.push(arg.clone());
                    positional_idx += 1;
                } else {
                    // Extra positional: still capture for caller inspection.
                    positionals.push(arg.clone());
                }
            }
            i += 1;
        }

        // Required positionals and flags.
        for (idx, p) in spec.positionals.iter().enumerate() {
            if p.required && idx >= positionals.len() {
                return Err(RouterError::MissingArg {
                    command: spec.name.clone(),
                    arg: p.name.clone(),
                });
            }
        }
        Ok(Invocation {
            command: spec.name.clone(),
            positionals,
            flags,
        })
    }

    /// All registered command names, sorted.
    pub fn commands(&self) -> Vec<String> {
        self.commands.keys().cloned().collect()
    }

    /// Commands in a group (empty group = ungrouped only when `group`
    /// filter is empty string semantics: pass None for all).
    pub fn list(&self, group: Option<&str>) -> Vec<&CommandSpec> {
        self.commands
            .values()
            .filter(|c| group.map_or(true, |g| c.group == g))
            .collect()
    }

    /// Render a help listing, optionally filtered by group.
    pub fn help(&self, group: Option<&str>) -> String {
        let mut out = String::new();
        let cmds = self.list(group);
        let mut last_group = String::new();
        for c in cmds {
            if !c.group.is_empty() && c.group != last_group {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(&format!("{}:\n", c.group));
                last_group = c.group.clone();
            }
            out.push_str(&format!("  {:<16} {}\n", c.name, c.summary));
        }
        out
    }

    /// Detailed help for one command (prefix-resolved).
    pub fn command_help(&self, word: &str) -> Result<String, RouterError> {
        let spec = self
            .commands
            .get(word)
            .or_else(|| {
                let cands: Vec<&String> = self
                    .commands
                    .keys()
                    .filter(|k| k.starts_with(word))
                    .collect();
                if cands.len() == 1 {
                    self.commands.get(cands[0])
                } else {
                    None
                }
            })
            .ok_or_else(|| RouterError::NoMatch(word.to_string()))?;
        let mut out = format!(
            "{}\n  {}\n\nUsage: {}\n",
            spec.name, spec.summary, spec.usage
        );
        if !spec.positionals.is_empty() {
            out.push_str("Arguments:\n");
            for p in &spec.positionals {
                let req = if p.required { "" } else { " [optional]" };
                out.push_str(&format!("  {:<14} {}{}\n", p.name, p.help, req));
            }
        }
        if !spec.flags.is_empty() {
            out.push_str("Flags:\n");
            for f in &spec.flags {
                let mut names = format!("--{}", f.name);
                if let Some(s) = f.short {
                    names = format!("-{s}, {names}");
                }
                let val = if f.takes_value { " <value>" } else { "" };
                out.push_str(&format!("  {:<22} {}{}\n", names, f.help, val));
            }
        }
        Ok(out)
    }

    /// Recorded registration conflicts (for diagnostics).
    pub fn conflicts(&self) -> &[String] {
        &self.conflicts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_router() -> CliRouter {
        let mut r = CliRouter::new();
        r.register(
            CommandSpec::new(
                "build",
                "Build the project",
                "tool build [target] [--release] [-j N]",
            )
            .group("dev")
            .flag(FlagSpec::flag("release", Some('r'), "Release build"))
            .flag(FlagSpec::option("jobs", Some('j'), "Parallel jobs"))
            .flag(FlagSpec::flag("verbose", Some('v'), "Verbose output"))
            .positional(PositionalSpec {
                name: "target".into(),
                required: false,
                help: "Target triple".into(),
            }),
        )
        .unwrap();
        r.register(
            CommandSpec::new(
                "build-docs",
                "Build documentation",
                "tool build-docs [--html]",
            )
            .group("dev")
            .flag(FlagSpec::flag("html", None, "HTML output")),
        )
        .unwrap();
        r.register(CommandSpec::new("status", "Show status", "tool status").group("ops"))
            .unwrap();
        r
    }

    fn argv(words: &[&str]) -> Vec<String> {
        words.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn exact_match_parses_flags_and_positionals() {
        let r = sample_router();
        let inv = r
            .resolve(&argv(&[
                "build",
                "x86_64",
                "--release",
                "-j",
                "8",
                "--verbose",
            ]))
            .unwrap();
        assert_eq!(inv.command, "build");
        assert_eq!(inv.positionals, vec!["x86_64"]);
        assert_eq!(inv.flags["release"], vec![""]);
        assert_eq!(inv.flags["jobs"], vec!["8"]);
        assert_eq!(inv.flags["verbose"], vec![""]);
    }

    #[test]
    fn long_equals_and_short_cluster() {
        let r = sample_router();
        let inv = r.resolve(&argv(&["build", "--jobs=4", "-rv"])).unwrap();
        assert_eq!(inv.flags["jobs"], vec!["4"]);
        assert_eq!(inv.flags["release"], vec![""]);
        assert_eq!(inv.flags["verbose"], vec![""]);
    }

    #[test]
    fn prefix_resolution_and_ambiguity() {
        let r = sample_router();
        assert_eq!(r.resolve(&argv(&["sta"])).unwrap().command, "status");
        match r.resolve(&argv(&["bui"])) {
            Err(RouterError::Ambiguous { candidates, .. }) => {
                assert_eq!(candidates, vec!["build", "build-docs"]);
            }
            other => panic!("expected ambiguous, got {other:?}"),
        }
    }

    #[test]
    fn unknown_command_and_flag_rejected() {
        let r = sample_router();
        assert!(matches!(
            r.resolve(&argv(&["nope"])),
            Err(RouterError::NoMatch(_))
        ));
        assert!(matches!(
            r.resolve(&argv(&["build", "--bogus"])),
            Err(RouterError::UnknownFlag { .. })
        ));
    }

    #[test]
    fn missing_value_and_duplicate_flag_rejected() {
        let r = sample_router();
        assert!(matches!(
            r.resolve(&argv(&["build", "-j"])),
            Err(RouterError::BadValue { .. })
        ));
        assert!(matches!(
            r.resolve(&argv(&["build", "--release", "-r"])),
            Err(RouterError::DuplicateFlag { .. })
        ));
    }

    #[test]
    fn double_dash_ends_flags() {
        let r = sample_router();
        let inv = r.resolve(&argv(&["build", "--", "--release"])).unwrap();
        assert_eq!(inv.positionals, vec!["--release"]);
        assert!(inv.flags.is_empty());
    }

    #[test]
    fn registration_conflicts_rejected() {
        let mut r = CliRouter::new();
        let dup = CommandSpec::new("a", "a", "a");
        r.register(dup.clone()).unwrap();
        assert!(matches!(
            r.register(dup),
            Err(RouterError::DuplicateCommand(_))
        ));
        let bad = CommandSpec::new("b", "b", "b")
            .flag(FlagSpec::flag("x", None, ""))
            .flag(FlagSpec::flag("x", None, ""));
        assert!(matches!(
            r.register(bad),
            Err(RouterError::DuplicateArg { .. })
        ));
        assert!(!r.conflicts().is_empty());
    }

    #[test]
    fn help_and_group_listing() {
        let r = sample_router();
        let dev = r.list(Some("dev"));
        assert_eq!(dev.len(), 2);
        let all = r.help(None);
        assert!(all.contains("dev:") && all.contains("ops:"));
        let ch = r.command_help("build").unwrap();
        assert!(ch.contains("--release") && ch.contains("target"));
    }
}
