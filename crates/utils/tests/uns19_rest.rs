// UNS-19 rest: transmission-edit, -show and -remote parse their options through the safe tr_getopt path (Option<&CStr> optarg).
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

fn make_torrent(tag: &str) -> (PathBuf, PathBuf) {
    let base = std::env::temp_dir().join(format!("uns19-rest-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let dir = base.join("data");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.bin"), vec![7u8; 4096]).unwrap();
    let out = base.join("t.torrent");
    let st = Command::new(env!("CARGO_BIN_EXE_transmission-create"))
        .args([
            "-o",
            out.to_str().unwrap(),
            "-t",
            "http://t.invalid/a",
            "-r",
            "src0",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(st.status.code(), Some(0));
    (base, out)
}

fn run(bin: &str, args: &[&str]) -> Output {
    Command::new(bin).args(args).output().unwrap()
}

#[test]
fn uns19_edit_options_edit_the_torrent() {
    let (base, t) = make_torrent("edit");
    let t = t.to_str().unwrap();
    let edit = env!("CARGO_BIN_EXE_transmission-edit");
    let o = run(edit, &["-a", "http://added.invalid/x", "-s", "newsrc", t]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    let bytes = std::fs::read(t).unwrap();
    assert!(contains(&bytes, b"http://added.invalid/x"));
    assert!(contains(&bytes, b"6:source6:newsrc"));
    let o = run(edit, &["-r", "t.invalid", "r.invalid", t]);
    assert_eq!(o.status.code(), Some(0));
    let bytes = std::fs::read(t).unwrap();
    assert!(contains(&bytes, b"http://r.invalid/a"));
    assert!(!contains(&bytes, b"http://t.invalid/a"));
    let o = run(edit, &["-d", "http://added.invalid/x", t]);
    assert_eq!(o.status.code(), Some(0));
    assert!(!contains(
        &std::fs::read(t).unwrap(),
        b"http://added.invalid/x"
    ));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn uns19_edit_unknown_option_and_missing_args_exit_1() {
    let edit = env!("CARGO_BIN_EXE_transmission-edit");
    assert_eq!(run(edit, &["--no-such-option"]).status.code(), Some(1));
    assert_eq!(run(edit, &["x.torrent"]).status.code(), Some(1));
    assert_eq!(run(edit, &["-r", "only-one"]).status.code(), Some(1));
}

#[test]
fn uns19_show_filename_reaches_the_output() {
    let (base, t) = make_torrent("show");
    let show = env!("CARGO_BIN_EXE_transmission-show");
    let o = run(show, &[t.to_str().unwrap()]);
    assert_eq!(
        o.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(contains(&o.stdout, b"Name: data"));
    assert!(contains(
        &o.stdout,
        format!("File: {}", t.display()).as_bytes()
    ));
    assert!(contains(&o.stdout, b"http://t.invalid/a"));
    let o = run(show, &["-m", t.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0));
    assert!(contains(&o.stdout, b"magnet:?xt=urn:btih:"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn uns19_show_errors_exit_1() {
    let show = env!("CARGO_BIN_EXE_transmission-show");
    assert_eq!(run(show, &["--no-such-option"]).status.code(), Some(1));
    assert_eq!(run(show, &[]).status.code(), Some(1));
    let o = run(show, &["/nonexistent/uns19.torrent"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(contains(
        &o.stderr,
        b"Error parsing torrent file '/nonexistent/uns19.torrent'"
    ));
}

#[test]
fn uns19_remote_options_and_unknown_option() {
    let remote = env!("CARGO_BIN_EXE_transmission-remote");
    let o = run(remote, &["-V"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(contains(&o.stderr, b"transmission-remote"));
    // an unreachable endpoint: the argument reaches the request, the connection fails (exit 1)
    let o = run(remote, &["127.0.0.1:1", "-n", "user:pw", "-l"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(contains(&o.stderr, b"127.0.0.1:1"));
    let o = run(remote, &["--no-such-option"]);
    assert_ne!(o.status.code(), Some(0));
    let _ = Path::new("");
}
