// BUG-51a regression tests (A14-B1, A14-B2, A14-B11, UB-utils-003, UB-show-300). Not translated from upstream.
// They run the real binaries with a wall-clock bound; `--scrape` talks to an in-process tracker stub on 127.0.0.1.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn tmp(name: &str) -> String {
    format!(
        "{}/bug51a_{}_{}",
        env!("CARGO_TARGET_TMPDIR"),
        name,
        std::process::id()
    )
}

/// Run a command; kill it after `secs` seconds. Returns (output, timed_out).
fn run_bounded(mut cmd: Command, secs: u64) -> (Output, bool) {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = child.stdout.take().unwrap();
    let mut err = child.stderr.take().unwrap();
    let to = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = out.read_to_end(&mut b);
        b
    });
    let te = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = err.read_to_end(&mut b);
        b
    });
    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s;
        }
        if start.elapsed() > Duration::from_secs(secs) {
            timed_out = true;
            let _ = child.kill();
            break child.wait().unwrap();
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    (
        Output {
            status,
            stdout: to.join().unwrap(),
            stderr: te.join().unwrap(),
        },
        timed_out,
    )
}

fn bstr(s: &[u8]) -> Vec<u8> {
    let mut v = format!("{}:", s.len()).into_bytes();
    v.extend_from_slice(s);
    v
}

fn single_file_torrent(announce: &str, name: &str) -> Vec<u8> {
    let mut info = b"d6:lengthi5e4:name".to_vec();
    info.extend(bstr(name.as_bytes()));
    info.extend(b"12:piece lengthi16384e6:pieces20:");
    info.extend([7u8; 20]);
    info.push(b'e');
    let mut t = b"d8:announce".to_vec();
    t.extend(bstr(announce.as_bytes()));
    t.extend(b"4:info");
    t.extend(info);
    t.push(b'e');
    t
}

// ---- A14-B1: transmission-edit -r "" ----
#[test]
fn bug51a_edit_empty_needle_is_rejected() {
    let path = format!("{}.torrent", tmp("edit"));
    let torrent = single_file_torrent("http://x/announce", "n");
    std::fs::write(&path, &torrent).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-edit"));
    cmd.args(["-r", "", "http://y"]).arg(&path);
    let (out, timed_out) = run_bounded(cmd, 5);
    let after = std::fs::read(&path).unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(
        !timed_out,
        "transmission-edit -r '' hung (killed after 5 s)"
    );
    assert_eq!(
        out.status.code(),
        Some(1),
        "stdout: {} stderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(after, torrent, "file must be unchanged");
}

// ---- A14-B11: transmission-create -s ----
fn run_create(size: &str, name: &str) -> (Output, bool, String) {
    let dir = tmp(name);
    let _ = std::fs::create_dir_all(&dir);
    std::fs::write(format!("{dir}/f.bin"), vec![1u8; 4096]).unwrap();
    let outp = format!("{dir}.torrent");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-create"));
    cmd.args(["-s", size, "-o", &outp, &dir]);
    let (o, t) = run_bounded(cmd, 20);
    (o, t, outp)
}

#[test]
fn bug51a_create_piece_size_overflow_is_rejected() {
    // 4194304 KiB = 2^32 bytes wraps to 0 in u32; 4194305 wraps to 1024
    for (size, tag) in [("4194304", "ov0"), ("4194305", "ov1")] {
        let (o, t, outp) = run_create(size, tag);
        assert!(!t, "create -s {size} hung");
        assert_eq!(
            o.status.code(),
            Some(1),
            "-s {size}: stdout {} stderr {}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        assert!(
            !std::path::Path::new(&outp).exists(),
            "-s {size}: no torrent must be written"
        );
    }
}

#[test]
fn bug51a_create_piece_size_not_power_of_two_is_rejected() {
    let (o, t, outp) = run_create("3", "np2");
    assert!(!t);
    assert_eq!(
        o.status.code(),
        Some(1),
        "stdout {} stderr {}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(!std::path::Path::new(&outp).exists());
}

#[test]
fn bug51a_create_piece_size_2m_still_works() {
    let (o, t, outp) = run_create("2M", "ok2m");
    assert!(!t);
    assert_eq!(
        o.status.code(),
        Some(0),
        "stdout {} stderr {}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    let data = std::fs::read(&outp).unwrap();
    let _ = std::fs::remove_file(&outp);
    assert!(String::from_utf8_lossy(&data).contains("12:piece lengthi2097152e"));
}

// ---- UB-show-300: equal-size entries with --bytes ----
#[test]
fn bug51a_show_bytes_sort_with_ties_is_deterministic() {
    let mut info = b"d5:filesl".to_vec();
    for i in 0..200 {
        info.extend(format!("d6:lengthi10e4:pathl{}:f{:03}ee", 4, i).into_bytes());
    }
    info.extend(b"e4:name1:d12:piece lengthi16384e6:pieces20:");
    info.extend([7u8; 20]);
    info.push(b'e');
    let mut t = b"d4:info".to_vec();
    t.extend(info);
    t.push(b'e');
    let path = format!("{}.torrent", tmp("sort"));
    std::fs::write(&path, &t).unwrap();
    let mut outs = Vec::new();
    for _ in 0..2 {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-show"));
        cmd.args(["--bytes", &path]);
        let (o, to) = run_bounded(cmd, 20);
        assert!(!to);
        assert!(
            o.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        outs.push(o.stdout);
    }
    let _ = std::fs::remove_file(&path);
    assert_eq!(outs[0], outs[1]);
    assert!(String::from_utf8_lossy(&outs[0]).contains("f199"));
}

// ---- A14-B2 / UB-utils-003: show --scrape against a local tracker stub ----
/// Serve `body` to every request on 127.0.0.1 (HTTP/1.0, one request per connection); returns the port.
fn tracker_stub(body: Vec<u8>) -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            let mut buf = [0u8; 4096];
            let _ = s.read(&mut buf);
            let head = format!(
                "HTTP/1.0 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = s.write_all(head.as_bytes());
            let _ = s.write_all(&body);
        }
    });
    port
}

fn show_hash(path: &str) -> Vec<u8> {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-show"));
    cmd.arg(path);
    let (o, _) = run_bounded(cmd, 20);
    let s = String::from_utf8_lossy(&o.stdout).into_owned();
    let hex = s
        .lines()
        .find_map(|l| l.trim().strip_prefix("Hash v1: "))
        .expect("Hash v1 line")
        .trim()
        .to_string();
    (0..hex.len() / 2)
        .map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

/// A torrent whose info hash contains a 0x00 byte (about 7.5 % of hashes).
fn torrent_with_nul_hash(announce: &str, path: &str) -> Vec<u8> {
    for i in 0..400 {
        let t = single_file_torrent(announce, &format!("nul{i}"));
        std::fs::write(path, &t).unwrap();
        let h = show_hash(path);
        if h.contains(&0) {
            return t;
        }
    }
    panic!("no hash with a NUL byte found");
}

fn run_scrape(body_for: impl Fn(&[u8]) -> Vec<u8>, name: &str) -> (Output, bool) {
    // two-step: the hash depends on the announce URL only through the torrent bytes, but the info dict
    // (and so the hash) does not contain it; pick the torrent with a placeholder port, read its hash,
    // start the stub, then rewrite the announce with the real port (same-length digits: 5).
    let path = format!("{}.torrent", tmp(name));
    let t = torrent_with_nul_hash("http://127.0.0.1:11111/announce", &path);
    let hash = show_hash(&path);
    let port = tracker_stub(body_for(&hash));
    let t = String::from_utf8(t).unwrap(); // the fixture is pure ASCII
    assert_eq!(
        port.to_string().len(),
        5,
        "ephemeral port must have 5 digits"
    );
    let t = t.replace("11111", &port.to_string());
    std::fs::write(&path, t.as_bytes()).unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-show"));
    cmd.args(["--scrape", &path]);
    let r = run_bounded(cmd, 30);
    let _ = std::fs::remove_file(&path);
    r
}

#[test]
fn bug51a_scrape_valid_body_with_nul_hash_prints_counts() {
    let (o, to) = run_scrape(
        |h| {
            let mut b = b"d5:filesd20:".to_vec();
            b.extend_from_slice(h);
            b.extend(b"d8:completei12e10:incompletei34eeee");
            b
        },
        "scrape_ok",
    );
    let so = String::from_utf8_lossy(&o.stdout);
    assert!(!to, "scrape hung; stdout: {so}");
    assert!(
        so.contains("12 seeders, 34 leechers"),
        "stdout: {so} stderr: {}",
        String::from_utf8_lossy(&o.stderr)
    );
}

#[test]
fn bug51a_scrape_bad_body_prints_error_without_panic() {
    let (o, to) = run_scrape(|_| b"this is not bencode".to_vec(), "scrape_bad");
    let so = String::from_utf8_lossy(&o.stdout);
    let se = String::from_utf8_lossy(&o.stderr);
    assert!(!to, "scrape hung");
    assert!(!se.contains("panicked"), "stderr: {se}");
    assert!(so.contains("error parsing scrape response"), "stdout: {so}");
}
