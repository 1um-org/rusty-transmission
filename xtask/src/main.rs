#![forbid(unsafe_code)]
#![allow(clippy::print_stdout, clippy::print_stderr)]

mod audit;
mod check;
mod check_dag;
#[cfg(test)]
mod check_tests;
mod image;
mod lexer;
mod rules_dag;
mod rules_lines;
mod rules_safety;
#[cfg(test)]
mod rules_tests;
mod sbom;
mod tier_t3;
mod tls_floor;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use check::TierArgs;

const VALID_MILESTONES: [&str; 7] = ["w0", "w2", "w3", "w4", "w5", "w6", "w7"];

fn main() -> ExitCode {
    if let Err(err) = dispatch() {
        eprintln!("xtask error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn dispatch() -> Result<(), String> {
    let root = workspace_root()?;
    let mut args = std::env::args().skip(1);
    let cmd = args.next().ok_or_else(usage)?;
    match cmd.as_str() {
        "check" => reject_extra(args).and_then(|()| check::run_check(&root)),
        "tier" => check::run_tier(&root, parse_tier(args)?),
        "check-dag" => {
            parse_opt(args, "--through-card").and_then(|c| check_dag::run(&root, c.as_deref()))
        }
        "audit" => reject_extra(args).and_then(|()| audit::run(&root)),
        "tls-floor" => parse_flag(args, "--build-oracle").and_then(|b| tls_floor::run(&root, b)),
        "sbom" => sbom::run(&root, args),
        "image" => parse_opt(args, "--tag").and_then(|t| image::run(&root, t.as_deref())),
        "-h" | "--help" | "help" => {
            println!("{}", usage());
            Ok(())
        }
        other => Err(format!("unknown `{other}`\n{}", usage())),
    }
}

fn workspace_root() -> Result<PathBuf, String> {
    let env_dir = std::env::var_os("CARGO_MANIFEST_DIR").map(PathBuf::from);
    if let Some(p) = env_dir.as_deref().and_then(|d| d.parent()) {
        return Ok(p.to_path_buf());
    }
    if let Some(p) = option_env!("CARGO_MANIFEST_DIR").and_then(|d| Path::new(d).parent()) {
        return Ok(p.to_path_buf());
    }
    std::env::current_dir().map_err(|e| format!("cwd: {e}"))
}

fn reject_extra(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    args.next()
        .map_or(Ok(()), |x| Err(format!("unexpected `{x}`")))
}

fn parse_flag(args: impl Iterator<Item = String>, flag: &str) -> Result<bool, String> {
    let mut seen = false;
    for arg in args {
        if arg == flag && !seen {
            seen = true;
        } else {
            return Err(format!("unexpected `{arg}`"));
        }
    }
    Ok(seen)
}

fn parse_opt(mut args: impl Iterator<Item = String>, flag: &str) -> Result<Option<String>, String> {
    let Some(arg) = args.next() else {
        return Ok(None);
    };
    if arg != flag {
        return Err(format!("unexpected `{arg}`"));
    }
    let val = args.next().ok_or_else(|| format!("missing `{flag}`"))?;
    reject_extra(args)?;
    Ok(Some(val))
}

fn parse_tier(mut args: impl Iterator<Item = String>) -> Result<TierArgs, String> {
    let t = args
        .next()
        .ok_or_else(|| format!("missing tier\n{}", usage()))?;
    let tier = match t.as_str() {
        "t0" => "t0",
        "t1" => "t1",
        "t2" => "t2",
        "t3" => "t3",
        other => return Err(format!("invalid tier `{other}` (expected t0|t1|t2|t3)")),
    };
    let mut out = TierArgs {
        tier,
        card: None,
        milestone: None,
        image: None,
        port_image: None,
        waive_port_bench: false,
        with_soak: false,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--card" => out.card = Some(args.next().ok_or("missing --card")?),
            "--milestone" => {
                let m = args.next().ok_or("missing --milestone")?;
                if !VALID_MILESTONES.contains(&m.as_str()) {
                    return Err(format!("invalid milestone `{m}` (expected w0|w2..w7)"));
                }
                out.milestone = Some(m);
            }
            "--image" if tier == "t3" && out.image.is_none() => {
                out.image = Some(
                    args.next()
                        .filter(|value| !value.is_empty() && !value.starts_with('-'))
                        .ok_or("--image requires a product image reference")?,
                );
            }
            "--port-image" => out.port_image = Some(args.next().ok_or("missing --port-image")?),
            "--waive-port-bench" => out.waive_port_bench = true,
            "--with-soak" if tier == "t3" && !out.with_soak => out.with_soak = true,
            other => return Err(format!("unknown tier flag `{other}`")),
        }
    }
    if out.port_image.is_some() && out.waive_port_bench {
        return Err("--port-image and --waive-port-bench are mutually exclusive".into());
    }
    Ok(out)
}

fn usage() -> String {
    "usage: cargo xtask <check|check-dag|audit|tls-floor|sbom|image|tier> [args]\n       cargo xtask tier t3 [--image REF] [--port-image REF | --waive-port-bench] [--with-soak]".into()
}
