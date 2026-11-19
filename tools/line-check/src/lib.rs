//! Line checker for the Transmission to Rust port (see `DECISIONS.md`, D-005).
//!
//! A `.rs` file is divided into sections. A section starts at a line whose
//! first non-whitespace text is `//@ upstream: <path>`. The lines of the
//! section whose first non-whitespace text is `//|` are the original lines;
//! they must match the upstream file line by line, in order.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::io;
use std::path::Path;

const SECTION_PREFIX: &str = "//@";
const ORIGINAL_PREFIX: &str = "//|";

/// One original line (`//|`) of a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginalLine {
    /// 1-based line number in the `.rs` file.
    pub line: usize,
    /// Text after `//| ` (one space removed), trailing whitespace kept.
    pub text: String,
}

/// A `//@ upstream:` section and its original lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Upstream path, relative to the upstream directory.
    pub upstream: String,
    /// 1-based line number of the `//@` marker.
    pub line: usize,
    pub originals: Vec<OriginalLine>,
}

/// A problem found while parsing, with its 1-based line number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub line: usize,
    pub message: String,
}

/// Result of parsing a `.rs` file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Parsed {
    pub sections: Vec<Section>,
    pub problems: Vec<Problem>,
}

/// The first problem found in a section, and the number of differing lines.
#[derive(Debug, PartialEq, Eq)]
pub struct SectionMismatch {
    /// 1-based `.rs` line the first problem refers to.
    pub line: usize,
    /// Description of the first problem, without location.
    pub message: String,
    /// Mismatched, extra and missing lines in the section.
    pub differing: usize,
}

/// Result of checking one `.rs` file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Each error is prefixed with `<file>:<line>:`.
    pub errors: Vec<String>,
    pub sections: usize,
    pub lines: usize,
}

impl Report {
    pub fn passed(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Splits a `.rs` source into sections and collects parse problems.
pub fn parse(source: &str) -> Parsed {
    let mut parsed = Parsed::default();
    for (index, raw) in source.lines().enumerate() {
        let line = index + 1;
        let trimmed = raw.trim_start();
        if let Some(rest) = trimmed.strip_prefix(SECTION_PREFIX) {
            match parse_upstream_path(rest) {
                Some(upstream) => parsed.sections.push(Section {
                    upstream: upstream.to_owned(),
                    line,
                    originals: Vec::new(),
                }),
                None => parsed.problems.push(Problem {
                    line,
                    message: format!(
                        "malformed marker {:?}; expected `//@ upstream: <path>`",
                        trimmed.trim_end()
                    ),
                }),
            }
        } else if let Some(rest) = trimmed.strip_prefix(ORIGINAL_PREFIX) {
            let text = rest.strip_prefix(' ').unwrap_or(rest);
            match parsed.sections.last_mut() {
                Some(section) => section.originals.push(OriginalLine {
                    line,
                    text: text.to_owned(),
                }),
                None => parsed.problems.push(Problem {
                    line,
                    message: "`//|` line before any `//@ upstream:` section".to_owned(),
                }),
            }
        }
    }
    parsed
}

fn parse_upstream_path(rest: &str) -> Option<&str> {
    let path = rest.trim().strip_prefix("upstream:")?.trim();
    (!path.is_empty()).then_some(path)
}

/// Compares the original lines of `section` with the lines of `upstream`.
///
/// Trailing whitespace is ignored on both sides. A final newline in
/// `upstream` does not create an extra line (see `str::lines`).
pub fn compare(section: &Section, upstream: &str) -> Option<SectionMismatch> {
    let expected: Vec<&str> = upstream.lines().collect();
    let found = &section.originals;
    let mut first: Option<(usize, String)> = None;
    let mut differing = 0;
    // records the first mismatch only; the message is built only for that one
    fn note(first: &mut Option<(usize, String)>, line: usize, message: impl FnOnce() -> String) {
        first.get_or_insert_with(|| (line, message()));
    }

    for (index, original) in found.iter().enumerate() {
        match expected.get(index) {
            Some(want) if want.trim_end() == original.text.trim_end() => {}
            Some(want) => {
                differing += 1;
                note(&mut first, original.line, || {
                    format!(
                        "upstream line {} differs: expected {:?}, found {:?}",
                        index + 1,
                        want,
                        original.text
                    )
                });
            }
            None => {
                differing += 1;
                note(&mut first, original.line, || {
                    format!(
                        "extra line {:?}: upstream has only {} lines",
                        original.text,
                        expected.len()
                    )
                });
            }
        }
    }

    if expected.len() > found.len() {
        differing += expected.len() - found.len();
        let index = found.len();
        note(&mut first, section.line, || {
            format!(
                "missing lines at end of section: first missing upstream line {} is {:?}",
                index + 1,
                expected[index]
            )
        });
    }

    first.map(|(line, message)| SectionMismatch {
        line,
        message,
        differing,
    })
}

/// Checks one `.rs` source against the upstream directory.
///
/// `file` is only used to prefix error messages.
pub fn check_source(file: &str, source: &str, upstream_dir: &Path) -> Report {
    let parsed = parse(source);
    let mut report = Report {
        sections: parsed.sections.len(),
        ..Report::default()
    };

    for problem in &parsed.problems {
        report
            .errors
            .push(format!("{file}:{}: {}", problem.line, problem.message));
    }
    if parsed.sections.is_empty() {
        report
            .errors
            .push(format!("{file}: no `//@ upstream:` sections found"));
    }

    let mut seen: HashMap<&str, usize> = HashMap::new();
    for section in &parsed.sections {
        report.lines += section.originals.len();

        if let Some(first_line) = seen.insert(section.upstream.as_str(), section.line) {
            report.errors.push(format!(
                "{file}:{}: section {}: upstream file already used by the section at line {first_line}",
                section.line, section.upstream
            ));
            continue;
        }

        let path = upstream_dir.join(&section.upstream);
        let upstream = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(err) => {
                let reason = if err.kind() == io::ErrorKind::NotFound {
                    "upstream file not found".to_owned()
                } else {
                    format!("cannot read upstream file ({err})")
                };
                report.errors.push(format!(
                    "{file}:{}: section {}: {reason}: {}",
                    section.line,
                    section.upstream,
                    path.display()
                ));
                continue;
            }
        };

        if let Some(mismatch) = compare(section, &upstream) {
            report.errors.push(format!(
                "{file}:{}: section {}: {} ({} differing line{})",
                mismatch.line,
                section.upstream,
                mismatch.message,
                mismatch.differing,
                if mismatch.differing == 1 { "" } else { "s" }
            ));
        }
    }

    report
}

/// Why `scaffold` failed; `Display` is the text the command line prints.
#[derive(Debug)]
pub enum ScaffoldError {
    /// An upstream file could not be read.
    Read {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
}

impl std::fmt::Display for ScaffoldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
        }
    }
}

impl std::error::Error for ScaffoldError {}

/// Builds a skeleton `.rs` file: for each upstream path, a `//@ upstream:`
/// marker followed by every upstream line as a `//|` line.
pub fn scaffold<P: AsRef<str>>(upstream_dir: &Path, paths: &[P]) -> Result<String, ScaffoldError> {
    let mut out = String::new();
    for (index, path) in paths.iter().enumerate() {
        let path = path.as_ref();
        let full = upstream_dir.join(path);
        let text = std::fs::read_to_string(&full)
            .map_err(|source| ScaffoldError::Read { path: full, source })?;
        if index > 0 {
            out.push('\n');
        }
        let _ = writeln!(out, "//@ upstream: {path}");
        for line in text.lines() {
            if line.is_empty() {
                out.push_str(ORIGINAL_PREFIX);
                out.push('\n');
            } else {
                let _ = writeln!(out, "{ORIGINAL_PREFIX} {line}");
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod support;

#[cfg(test)]
mod tests {
    use super::*;

    fn section(upstream: &str, originals: &[(usize, &str)]) -> Section {
        Section {
            upstream: upstream.to_owned(),
            line: 1,
            originals: originals
                .iter()
                .map(|(line, text)| OriginalLine {
                    line: *line,
                    text: (*text).to_owned(),
                })
                .collect(),
        }
    }

    use super::support::upstream_dir;

    #[test]
    fn parse_collects_original_lines_and_ignores_rust() {
        let src = "fn a() {}\n//@ upstream: libtransmission/x.h\n//| #pragma once\n    //|\n//|   two\n// [no-equivalent: x]\n//|\n";
        let parsed = parse(src);
        assert!(parsed.problems.is_empty());
        assert_eq!(parsed.sections.len(), 1);
        let s = &parsed.sections[0];
        assert_eq!(s.upstream, "libtransmission/x.h");
        assert_eq!(s.line, 2);
        let texts: Vec<(usize, &str)> = s
            .originals
            .iter()
            .map(|o| (o.line, o.text.as_str()))
            .collect();
        assert_eq!(
            texts,
            vec![(3, "#pragma once"), (4, ""), (5, "  two"), (7, "")]
        );
    }

    #[test]
    fn parse_keeps_text_after_one_space_verbatim() {
        let parsed = parse("//@ upstream: a\n//|     indented\n//|\ttab\n//|tight\n");
        let texts: Vec<&str> = parsed.sections[0]
            .originals
            .iter()
            .map(|o| o.text.as_str())
            .collect();
        assert_eq!(texts, vec!["    indented", "\ttab", "tight"]);
    }

    #[test]
    fn parse_reports_original_before_section() {
        let parsed = parse("//| early\n//@ upstream: a\n");
        assert_eq!(parsed.problems.len(), 1);
        assert_eq!(parsed.problems[0].line, 1);
        assert!(parsed.problems[0].message.contains("before any"));
    }

    #[test]
    fn parse_reports_malformed_markers() {
        for bad in ["//@ something else", "//@ upstream:", "//@"] {
            let parsed = parse(&format!("{bad}\n"));
            assert!(parsed.sections.is_empty(), "{bad}");
            assert_eq!(parsed.problems.len(), 1, "{bad}");
            assert!(parsed.problems[0].message.contains("malformed marker"));
        }
    }

    #[test]
    fn compare_identical_passes() {
        let s = section("a", &[(1, "x"), (2, ""), (3, "    y")]);
        assert_eq!(compare(&s, "x\n\n    y\n"), None);
    }

    #[test]
    fn compare_ignores_trailing_whitespace_only() {
        let s = section("a", &[(1, "x   "), (2, "y\t")]);
        assert_eq!(compare(&s, "x\ny"), None);
        let s = section("a", &[(1, "  x")]);
        assert!(compare(&s, "x").is_some());
    }

    #[test]
    fn compare_final_newline_adds_no_line() {
        let s = section("a", &[(1, "a")]);
        assert_eq!(compare(&s, "a\n"), None);
        assert_eq!(compare(&s, "a"), None);
        let s = section("a", &[(1, "a")]);
        let m = compare(&s, "a\n\n").expect("one missing line");
        assert_eq!(m.differing, 1);
    }

    #[test]
    fn compare_reports_first_mismatch_and_count() {
        let s = section("a", &[(10, "one"), (11, "TWO"), (12, "THREE")]);
        let m = compare(&s, "one\ntwo\nthree\n").expect("mismatch");
        assert_eq!(m.line, 11);
        assert_eq!(m.differing, 2);
        assert_eq!(
            m.message,
            "upstream line 2 differs: expected \"two\", found \"TWO\""
        );
    }

    #[test]
    fn compare_reports_missing_at_end() {
        let s = section("a", &[(5, "one")]);
        let m = compare(&s, "one\ntwo\nthree\n").expect("missing");
        assert_eq!(m.line, 1);
        assert_eq!(m.differing, 2);
        assert!(m.message.contains("first missing upstream line 2"));
        assert!(m.message.contains("\"two\""));
    }

    #[test]
    fn compare_reports_extra_lines() {
        let s = section("a", &[(1, "one"), (2, "two"), (3, "extra")]);
        let m = compare(&s, "one\ntwo\n").expect("extra");
        assert_eq!(m.line, 3);
        assert_eq!(m.differing, 1);
        assert!(m.message.contains("extra line \"extra\""));
    }

    #[test]
    fn check_source_reports_missing_upstream_file() {
        let src = "//@ upstream: does/not/exist.h\n//| x\n";
        let report = check_source("f.rs", src, &upstream_dir());
        assert_eq!(report.errors.len(), 1);
        assert!(report.errors[0]
            .starts_with("f.rs:1: section does/not/exist.h: upstream file not found"));
    }

    #[test]
    fn check_source_rejects_duplicate_upstream() {
        let src =
            "//@ upstream: libtransmission/error.cc\n//@ upstream: libtransmission/error.cc\n";
        let report = check_source("f.rs", src, &upstream_dir());
        assert!(report
            .errors
            .iter()
            .any(|e| e.contains("f.rs:2:") && e.contains("already used by the section at line 1")));
    }

    #[test]
    fn check_source_rejects_file_without_sections() {
        let report = check_source("f.rs", "fn main() {}\n", &upstream_dir());
        assert_eq!(report.errors.len(), 1);
        assert!(report.errors[0].contains("no `//@ upstream:` sections found"));
        assert!(!report.passed());
    }

    #[test]
    fn scaffold_output_passes_checker() {
        let paths = vec![
            "libtransmission/error.h".to_owned(),
            "libtransmission/error.cc".to_owned(),
        ];
        let text = scaffold(&upstream_dir(), &paths).expect("scaffold");
        let report = check_source("scaffold.rs", &text, &upstream_dir());
        assert!(report.passed(), "{:?}", report.errors);
        assert_eq!(report.sections, 2);
        assert_eq!(report.lines, 90);
    }

    #[test]
    fn scaffold_rejects_missing_path() {
        let paths = vec!["libtransmission/no-such-file.h".to_owned()];
        assert!(scaffold(&upstream_dir(), &paths).is_err());
    }
}
