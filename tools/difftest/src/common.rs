//! Helpers shared by the three difftest drivers (`difftest`, `difftest-lib`, `difftest-peer`) and by
//! `lib_dht.rs` / `tests/lib_regress.rs`; included with `#[path]` in each crate root.
#![allow(dead_code)] // each driver uses a subset

use libtransmission::error::tr_error;
use libtransmission::peer_mse::DH;
use std::fmt::Write as _;

/// Escapes `\` and every byte outside 0x20..0x7f as `\xNN`.
pub fn esc(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b {
        if c == b'\\' {
            s.push_str("\\\\");
        } else if (0x20..0x7f).contains(&c) {
            s.push(c as char);
        } else {
            let _ = write!(s, "\\x{c:02x}");
        }
    }
    s
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|c| format!("{c:02x}")).collect()
}

/// Harness error: the record stream would be wrong, so stop with exit 2 (same as the C++ drivers).
pub fn die(msg: &str) -> ! {
    eprintln!("difftest: {msg}");
    std::process::exit(2)
}

static PANIC_MSG: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Remembers the text of the last panic (newlines as " | ") for `panic_text`.
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        if let Ok(mut m) = PANIC_MSG.lock() {
            *m = format!("{info}").replace('\n', " | ");
        }
    }));
}

/// The escaped text of the last panic seen by the hook.
pub fn panic_text() -> String {
    let msg = PANIC_MSG.lock().map(|m| m.clone()).unwrap_or_default();
    esc(msg.as_bytes())
}

/// The `STATUS ERR` record of the parser drivers.
pub fn status_err(o: &mut String, err: &tr_error) {
    let _ = writeln!(
        o,
        "STATUS ERR\nERRCODE {}\nERRMSG {}",
        err.code(),
        esc(err.message())
    );
}

/// Rust's runtime re-opens a closed fd 1 as /dev/null before main, so a closed stdout would
/// silently drop every record (exit 0). Refuse that case (HK12-BUG-61 follow-up, A11-FU).
pub fn refuse_closed_stdout() {
    if std::fs::read_link("/proc/self/fd/1").is_ok_and(|p| p == std::path::Path::new("/dev/null")) {
        die("stdout is /dev/null or was closed: records would be lost; redirect stdout to a file or pipe");
    }
}

/// libtransmission logs to stdout; keep records on a private copy of fd 1 (returned) and send the rest to stderr.
pub fn split_stdout() -> std::fs::File {
    use std::os::fd::AsFd as _;
    let rec_fd = std::io::stdout()
        .as_fd()
        .try_clone_to_owned()
        .unwrap_or_else(|e| die(&format!("cannot duplicate stdout: {e}")));
    // SAFETY: plain fd call at start-up, before any other thread touches the descriptors.
    if unsafe { libc::dup2(2, 1) } == -1 {
        die("cannot redirect stdout to stderr");
    }
    std::fs::File::from(rec_fd)
}

/// A DH with the private key and the peer's public key given as byte strings, zero-padded or truncated to
/// `PrivateKeySize` and `KeySize`; returns it with its own public key.
pub fn dh_with_peer(
    priv_: &[u8],
    peer: &[u8],
) -> (DH, libtransmission::peer_mse::DH__key_bigend_t) {
    let mut pk = [0u8; DH::PrivateKeySize];
    let n = priv_.len().min(pk.len());
    pk[..n].copy_from_slice(&priv_[..n]);
    let mut peer_key = [0u8; DH::KeySize];
    let n = peer.len().min(peer_key.len());
    peer_key[..n].copy_from_slice(&peer[..n]);
    let mut dh = DH::new(&pk);
    let public = dh.publicKey();
    dh.setPeerPublicKey(&peer_key);
    (dh, public)
}
