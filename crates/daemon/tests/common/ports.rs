// Port hand-out for the daemon test binaries (HK-50, with BUG-115 folded in as HK-52).
//
// Test binaries run in parallel as separate processes, each starting daemons on ports it picked itself. A port is
// therefore handed out only after
//  (a) an exclusive, non-blocking flock on a per-port claim file in one directory shared by all test processes
//      (`<temp_dir>/rt-daemon-test-ports/port-<n>`); the fd is kept until the process exits, so the kernel releases
//      the claim and no stale claim remains; a port whose claim fails is skipped;
//  (b) the bound, never-listening SO_REUSEADDR probe socket on 0.0.0.0, kept open to process exit, and the in-process
//      set of ports already handed out.
// The probe alone (HK-48) does not keep another binary's daemon off the port: that daemon sets SO_REUSEADDR too and
// listens fine. The claim file is what excludes it.
use std::os::unix::io::AsRawFd;
use std::sync::Mutex;

/// Ports handed out in this process.
static HANDED_OUT: Mutex<Vec<u16>> = Mutex::new(Vec::new());
/// Probe sockets, kept to process exit.
static HELD: Mutex<Vec<i32>> = Mutex::new(Vec::new());
/// Claim files, kept open (locked) to process exit.
static CLAIMS: Mutex<Vec<std::fs::File>> = Mutex::new(Vec::new());

fn claim_dir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join("rt-daemon-test-ports");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Claim `port` machine-wide (container-wide) for this process: true when this call took the exclusive lock, false
/// only on a lock conflict (another process, or an earlier claim in this process: a second claim from the same
/// process conflicts, and HANDED_OUT prevents repeats). Any other error (claim dir or file cannot be created or
/// opened, flock fails otherwise) panics with the path and the error. The lock lives until the process exits.
pub fn try_claim(port: u16) -> bool {
    let dir = claim_dir();
    let path = dir.join(format!("port-{port}"));
    if let Err(e) = std::fs::create_dir_all(&dir) {
        panic!("cannot create claim dir {}: {e}", dir.display());
    }
    let f = match std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
    {
        Ok(f) => f,
        Err(e) => panic!("cannot open claim file {}: {e}", path.display()),
    };
    // SAFETY: flock on an fd owned by `f`, which is alive for the call.
    let rc = unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if rc != 0 {
        let e = std::io::Error::last_os_error();
        if e.kind() == std::io::ErrorKind::WouldBlock {
            return false;
        }
        panic!("flock on claim file {} failed: {e}", path.display());
    }
    CLAIMS.lock().unwrap_or_else(|e| e.into_inner()).push(f);
    true
}

/// A port no other test in this process or any other test process was given, kept reserved until the process exits.
pub fn held_port() -> u16 {
    loop {
        // SAFETY: plain socket calls on an fd owned here; sockaddr_in is plain data and the sizes match.
        let (fd, port) = unsafe {
            let fd = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
            assert!(fd >= 0);
            // Close-on-exec so spawned daemons do not inherit the probe (fcntl form works on macOS too).
            assert_eq!(libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC), 0);
            let one: libc::c_int = 1;
            assert_eq!(
                libc::setsockopt(
                    fd,
                    libc::SOL_SOCKET,
                    libc::SO_REUSEADDR,
                    &one as *const _ as *const libc::c_void,
                    std::mem::size_of::<libc::c_int>() as libc::socklen_t
                ),
                0
            );
            let mut sa: libc::sockaddr_in = std::mem::zeroed();
            sa.sin_family = libc::AF_INET as libc::sa_family_t;
            let len = std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t;
            assert_eq!(
                libc::bind(fd, &sa as *const _ as *const libc::sockaddr, len),
                0
            );
            let mut got = len;
            assert_eq!(
                libc::getsockname(fd, &mut sa as *mut _ as *mut libc::sockaddr, &mut got),
                0
            );
            (fd, u16::from_be(sa.sin_port))
        };
        let mut seen = HANDED_OUT.lock().unwrap_or_else(|e| e.into_inner());
        if !seen.contains(&port) && try_claim(port) {
            seen.push(port);
            HELD.lock().unwrap_or_else(|e| e.into_inner()).push(fd);
            return port;
        }
        // SAFETY: fd was opened above and is not stored anywhere.
        unsafe { libc::close(fd) };
    }
}

/// Two distinct ports, each claimed and held.
pub fn two_free_ports() -> (u16, u16) {
    (held_port(), held_port())
}
