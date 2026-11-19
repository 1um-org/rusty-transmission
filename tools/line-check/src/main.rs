//! Command-line front end for the line checker. See `lib.rs` and D-005.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use line_check::{check_source, scaffold};

const USAGE: &str = "usage:
  line-check [--upstream <dir>] <file.rs>...
  line-check scaffold [--upstream <dir>] <upstream path>...

  --upstream <dir>  upstream checkout (default: upstream)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("line-check: {message}\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// What the command line asks for.
struct Options<'a> {
    scaffold_mode: bool,
    upstream: PathBuf,
    files: Vec<&'a str>,
}

/// Parses the arguments; `Ok(None)` means `--help` was given (usage already printed).
fn parse_args(args: &[String]) -> Result<Option<Options<'_>>, String> {
    let (scaffold_mode, rest) = match args.first().map(String::as_str) {
        Some("scaffold") => (true, &args[1..]),
        _ => (false, args),
    };

    let mut upstream = PathBuf::from("upstream");
    let mut files = Vec::new();
    let mut iter = rest.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--upstream" => {
                let dir = iter.next().ok_or("--upstream needs a directory")?;
                upstream = PathBuf::from(dir);
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(None);
            }
            option if option.starts_with('-') => return Err(format!("unknown option {option}")),
            _ => files.push(arg.as_str()),
        }
    }
    Ok(Some(Options {
        scaffold_mode,
        upstream,
        files,
    }))
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let Some(Options {
        scaffold_mode,
        upstream,
        files,
    }) = parse_args(args)?
    else {
        return Ok(ExitCode::SUCCESS);
    };

    if scaffold_mode {
        if files.is_empty() {
            return Err("scaffold needs at least one upstream path".to_owned());
        }
        return Ok(match scaffold(&upstream, &files) {
            Ok(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            Err(message) => {
                eprintln!("line-check: {message}");
                ExitCode::from(1)
            }
        });
    }

    if files.is_empty() {
        return Err("no input files".to_owned());
    }
    Ok(check_files(&upstream, &files))
}

/// Checks each file and prints its report; the exit code is 1 if any file failed.
fn check_files(upstream: &Path, files: &[&str]) -> ExitCode {
    let mut all_passed = true;
    for file in files {
        let source = match std::fs::read_to_string(file) {
            Ok(source) => source,
            Err(err) => {
                eprintln!("{file}: cannot read file ({err})");
                all_passed = false;
                continue;
            }
        };
        let report = check_source(file, &source, upstream);
        if report.passed() {
            println!(
                "OK {file} ({} sections, {} lines)",
                report.sections, report.lines
            );
        } else {
            for error in &report.errors {
                eprintln!("error: {error}");
            }
            all_passed = false;
        }
    }

    if all_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
