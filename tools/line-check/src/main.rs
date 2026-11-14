//! Command-line front end for the line checker. See `lib.rs` and D-005.

use std::path::PathBuf;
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

fn run(args: &[String]) -> Result<ExitCode, String> {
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
                return Ok(ExitCode::SUCCESS);
            }
            option if option.starts_with('-') => return Err(format!("unknown option {option}")),
            _ => files.push(arg.clone()),
        }
    }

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

    let mut all_passed = true;
    for file in &files {
        let source = match std::fs::read_to_string(file) {
            Ok(source) => source,
            Err(err) => {
                eprintln!("{file}: cannot read file ({err})");
                all_passed = false;
                continue;
            }
        };
        let report = check_source(file, &source, &upstream);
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

    Ok(if all_passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
