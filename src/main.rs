#![forbid(unsafe_code)]

//! cli-router — command-routing model CLI.
//!
//! Commands:
//!   demo                  register sample commands and resolve samples
//!   list [group]          list registered commands (demo set)
//!   help <cmd>            detailed help for a command
//!   resolve <argv...>     resolve argv against the demo command set

use sigmaos_cli_router_lib::router::{CliRouter, CommandSpec, FlagSpec, PositionalSpec};
use std::process::ExitCode;

fn demo_router() -> CliRouter {
    let mut r = CliRouter::new();
    let _ = r.register(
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
    );
    let _ = r.register(
        CommandSpec::new(
            "build-docs",
            "Build documentation",
            "tool build-docs [--html]",
        )
        .group("dev")
        .flag(FlagSpec::flag("html", None, "HTML output")),
    );
    let _ = r.register(
        CommandSpec::new(
            "deploy",
            "Deploy artifacts",
            "tool deploy <env> [--dry-run]",
        )
        .group("ops")
        .flag(FlagSpec::flag("dry-run", Some('n'), "Dry run"))
        .positional(PositionalSpec {
            name: "env".into(),
            required: true,
            help: "Environment name".into(),
        }),
    );
    let _ = r.register(CommandSpec::new("status", "Show status", "tool status").group("ops"));
    r
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("usage: cli-router demo | list [group] | help <cmd> | resolve <argv...>");
        return ExitCode::from(2);
    };
    let r = demo_router();
    match cmd {
        "demo" => {
            // (argv, expect_ok) — errors are expected outcomes, not failures
            let samples: Vec<(Vec<&str>, bool)> = vec![
                (vec!["build", "x86_64", "--release"], true),
                (vec!["bui"], false), // ambiguous prefix
                (vec!["deploy", "prod", "-n"], true),
                (vec!["deploy"], false),            // missing required env
                (vec!["status", "--bogus"], false), // unknown flag
                (vec!["sta"], true),                // unique prefix
            ];
            let mut ok = true;
            for (words, expect_ok) in &samples {
                let argv: Vec<String> = words.iter().map(|s| s.to_string()).collect();
                match (r.resolve(&argv), expect_ok) {
                    (Ok(inv), true) => println!(
                        "resolve {:?} -> command={} pos={:?} flags={:?}",
                        words, inv.command, inv.positionals, inv.flags
                    ),
                    (Err(e), false) => println!("resolve {:?} -> expected error: {e}", words),
                    (Ok(inv), false) => {
                        println!("resolve {:?} -> UNEXPECTED ok: {}", words, inv.command);
                        ok = false;
                    }
                    (Err(e), true) => {
                        println!("resolve {:?} -> UNEXPECTED error: {e}", words);
                        ok = false;
                    }
                }
            }
            println!("demo complete ok={ok}");
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "list" => {
            let group = args.get(1).map(String::as_str);
            print!("{}", r.help(group));
            ExitCode::SUCCESS
        }
        "help" => {
            let Some(name) = args.get(1) else {
                eprintln!("usage: cli-router help <cmd>");
                return ExitCode::from(2);
            };
            match r.command_help(name) {
                Ok(h) => {
                    print!("{h}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "resolve" => {
            if args.len() < 2 {
                eprintln!("usage: cli-router resolve <argv...>");
                return ExitCode::from(2);
            }
            match r.resolve(&args[1..]) {
                Ok(inv) => {
                    println!("command: {}", inv.command);
                    println!("positionals: {:?}", inv.positionals);
                    println!("flags: {:?}", inv.flags);
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    }
}
