// Phase 6 regression tests for unit U-E (not translated from upstream; no line format, no ledger row).
// UB-makemeta-001, UB-makemeta-002, UB-web_utils-001 (docs/phase6/ue.md).
use crate::makemeta::*;
use crate::web_utils::*;
use crate::*;
use std::sync::mpsc;
use std::time::Duration;

/// Fresh scratch directory under the system temp dir; removed by the caller.
fn scratch_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("p6-ue-{}-{}-{:?}", tag, std::process::id(), std::thread::current().id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn sitename_of(url: &[u8]) -> Vec<u8> {
    let parsed = tr_urlParseTracker(url).expect("tracker url parses");
    // SAFETY: sitename points into `parsed`/`url`, both alive here.
    unsafe { &*parsed.sitename }.to_vec()
}

// UB-makemeta-001: a file that is shorter on disk than when the builder scanned it made the checksum
// worker spin forever (the read result was ignored). It must now finish with an error.
#[test]
fn makemeta_checksums_of_truncated_file_report_error_instead_of_hanging() {
    let dir = scratch_dir("trunc");
    let file = dir.join("payload.bin");
    std::fs::write(&file, vec![0x5au8; 100_000]).unwrap();

    // leaked while the test runs: with the bug present the worker thread keeps using it after the assertion fails.
    // It is reclaimed below once the worker has reported success (the thread no longer touches it after `send`).
    let builder: &'static mut tr_metainfo_builder = Box::leak(Box::new(tr_metainfo_builder::new(file.to_str().unwrap().as_bytes())));
    let reclaim = builder as *mut tr_metainfo_builder;
    assert_eq!(builder.total_size(), 100_000);
    // shrink the file after the scan
    std::fs::OpenOptions::new().write(true).open(&file).unwrap().set_len(10).unwrap();

    let (tx, rx) = mpsc::channel();
    // the pointer is inert; the one dereference below is in the worker thread, which alone uses the leaked builder
    let builder_ptr = shim::SendPtr::new(builder as *mut tr_metainfo_builder);
    // the worker may spin forever when the bug is present, so it is detached and the wait has a deadline
    std::thread::spawn(move || {
        let builder_ptr = builder_ptr.get();
        // SAFETY: the builder is leaked, so it outlives the thread.
        let error = unsafe { &mut *builder_ptr }.make_checksums().get();
        let _ = tx.send(error.operator_bool());
    });
    let got = rx.recv_timeout(Duration::from_secs(20));
    assert_eq!(got, Ok(true), "make_checksums must return an error for a truncated file");
    // SAFETY: `reclaim` came from Box::leak above; the worker finished with the builder before it sent the result, and nothing else holds it.
    drop(unsafe { Box::from_raw(reclaim) });
    let _ = std::fs::remove_dir_all(&dir);
}

// UB-makemeta-002: two files in one folder whose names differ only by case collided in the ordered set
// and the later one was silently dropped from the torrent. Needs a case-sensitive file system.
#[test]
fn makemeta_keeps_files_whose_names_differ_only_by_case() {
    // B19: the scratch dir is removed on every exit path (RAII), including the skip below.
    let scratch = scratch_dir("case");
    let _cleanup = RemoveOnDrop(scratch.clone());
    let dir = scratch.join("top");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("a.txt"), b"lower").unwrap();
    std::fs::write(dir.join("A.txt"), b"upper").unwrap();
    if std::fs::read(dir.join("a.txt")).unwrap() != b"lower" {
        // case-insensitive file system: the two names are the same file, nothing to test.
        // Reported as a skip, not a silent pass.
        eprintln!("SKIPPED: case-insensitive file system, UB-makemeta-002 not tested");
        return;
    }
    std::fs::write(dir.join("b.txt"), b"other").unwrap();

    let builder = tr_metainfo_builder::new(dir.to_str().unwrap().as_bytes());
    assert_eq!(builder.file_count(), 3);
    let mut names: Vec<Vec<u8>> = (0..builder.file_count()).map(|i| builder.path(i).clone()).collect();
    names.sort();
    assert_eq!(names, vec![b"top/A.txt".to_vec(), b"top/a.txt".to_vec(), b"top/b.txt".to_vec()]);
}

/// Removes a directory tree when dropped (test cleanup on every exit path).
struct RemoveOnDrop(std::path::PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// UB-web_utils-001 (left, see docs/phase6/ue.md): the only caller of getSiteName is tr_urlParse, which
// rejects non-ASCII bytes before the host is looked at, and libpsl's ASCII path lowercases in place without
// changing the length, so the offset taken in the lowercased copy is valid in the original. This pins that
// premise: the site name of mixed-case and punycode hosts is cut at the right place, non-ASCII hosts are refused.
#[test]
fn web_utils_sitename_of_mixed_case_hosts_matches_lowercase_host() {
    for (url, want) in [
        ("http://WWW.Example.CO.UK/a", "Example"),
        ("http://www.example.co.uk/a", "example"),
        ("http://XN--MNCHEN-3YA.EXAMPLE.CO.UK/a", "EXAMPLE"),
        ("http://XN--80AO21A.XN--80AO21A.XN--80AO21A.EXAMPLE.CO.UK/a", "EXAMPLE"),
    ] {
        assert_eq!(sitename_of(url.as_bytes()), want.as_bytes(), "{url}");
    }
    assert!(tr_urlParseTracker("http://\u{130}.EXAMPLE.CO.UK/a".as_bytes()).is_none());
    assert!(tr_urlParseTracker("http://www.\u{212a}.EXAMPLE.CO.UK/a".as_bytes()).is_none());
}
