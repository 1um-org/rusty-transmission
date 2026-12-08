#![forbid(unsafe_code)]

use std::collections::hash_map::RandomState;
use std::fs::{self, File};
use std::hash::BuildHasher as _;
use std::io::{self, Read as _, Write as _};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;
use serde_json::{Value, json};

pub type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
pub const SESSION_ID: &str = "x-transmission-session-id";
pub const RPC: &str = "/transmission/rpc";
pub const BIND_ATTEMPTS: usize = 5;

pub fn bind_test_listener(ip: IpAddr) -> io::Result<TcpListener> {
    let (base, span) = (20_000u16, 11_999u16);
    let start = (RandomState::new().hash_one(std::process::id()) % u64::from(span)) as u16;
    for offset in 0..span {
        match TcpListener::bind(SocketAddr::new(ip, base + (start + offset) % span)) {
            Ok(listener) => return Ok(listener),
            Err(err) if err.kind() == io::ErrorKind::AddrInUse => continue,
            Err(err) => return Err(err),
        }
    }
    Err(io::Error::new(io::ErrorKind::AddrInUse, "no free port"))
}

struct ChildGuard(Option<Child>);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn read_stderr(dir: &Path) -> String {
    fs::read_to_string(dir.join("stderr.log")).unwrap_or_default()
}

fn is_rpc_addr_in_use(msg: &str) -> bool {
    let Some(line) = msg.lines().rev().find(|l| !l.trim().is_empty()) else {
        return false;
    };
    let lower = line.trim().to_ascii_lowercase();
    lower.starts_with("rpc bind failed:") && lower.contains("address already in use")
}

fn started_count(dir: &Path) -> usize {
    fs::read_to_string(dir.join("daemon.log"))
        .map_or(0, |log| log.matches("Transmission session started").count())
}

fn wait_rpc(c: &mut Child, dir: &Path, ep: &Endpoint, prev: usize) -> TestResult<Option<String>> {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(status) = c.try_wait()? {
            let msg = read_stderr(dir);
            let diag = format!("daemon exited {status}: {}", msg.trim());
            if matches!(ep, Endpoint::Tcp(_)) && is_rpc_addr_in_use(&msg) {
                return Ok(Some(diag));
            }
            return Err(io::Error::other(diag).into());
        }
        let ready =
            started_count(dir) > prev && ep.request("POST", RPC, "localhost", &[], b"").is_ok();
        if ready && c.try_wait()?.is_none() {
            return Ok(None);
        }
        if Instant::now() >= deadline {
            let _ = c.kill();
            let _ = c.wait();
            let msg = format!("RPC did not listen within 8s: {}", read_stderr(dir).trim());
            return Err(io::Error::other(msg).into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

pub fn spawn_child(
    dir: &Path,
    overrides: &Value,
    unix: bool,
    v6: bool,
    env: &[(&str, &str)],
) -> TestResult<(Child, Endpoint)> {
    const V4: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
    const V6: IpAddr = IpAddr::V6(Ipv6Addr::LOCALHOST);
    let ip = if v6 { V6 } else { V4 };
    let mut last_diag = String::new();
    for _ in 0..if unix { 1 } else { BIND_ATTEMPTS } {
        let (ep, bind, port, reserved) = if unix {
            let p = dir.join("rpc");
            let addr = format!("unix:{}", p.display());
            (Endpoint::Unix(p), addr, 0, None)
        } else {
            let l = bind_test_listener(ip)?;
            let a = l.local_addr()?;
            (Endpoint::Tcp(a), a.ip().to_string(), a.port(), Some(l))
        };
        let mut settings = json!({
            "rpc_bind_address": bind, "rpc_port": port, "download_dir": dir, "peer_port": 0,
            "bind_address_ipv4": "127.0.0.1", "bind_address_ipv6": "::1", "dht_enabled": false,
            "lpd_enabled": false, "port_forwarding_enabled": false, "watch_dir_enabled": false
        });
        if let (Some(map), Some(extra)) = (settings.as_object_mut(), overrides.as_object()) {
            map.extend(extra.clone());
        }
        fs::write(dir.join("settings.json"), settings.to_string())?;
        let stderr = File::create(dir.join("stderr.log"))?;
        let prev = started_count(dir);
        drop(reserved);
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"));
        cmd.env_clear().envs(env.iter().copied());
        cmd.args(["-f", "-g"]).arg(dir);
        cmd.arg("-x").arg(dir.join("daemon.pid"));
        cmd.arg("--logfile").arg(dir.join("daemon.log"));
        cmd.stdout(Stdio::null()).stderr(Stdio::from(stderr));
        let mut guard = ChildGuard(Some(cmd.spawn()?));
        if let Some(child) = guard.0.as_mut() {
            if let Some(diag) = wait_rpc(child, dir, &ep, prev)? {
                last_diag = diag;
            } else if let Some(child) = guard.0.take() {
                return Ok((child, ep));
            }
        }
    }
    let msg = format!("RPC bind failed after {BIND_ATTEMPTS} attempts: {last_diag}");
    Err(io::Error::other(msg).into())
}

pub struct Daemon {
    pub directory: PathBuf,
    pub endpoint: Endpoint,
    child: Child,
}

pub enum Endpoint {
    Tcp(SocketAddr),
    Unix(PathBuf),
}

impl Daemon {
    pub fn start(case: &str, overrides: &Value, unix: bool) -> TestResult<Self> {
        Self::start_with_env(case, overrides, unix, &[])
    }

    pub fn start_with_env(
        case: &str,
        overrides: &Value,
        unix: bool,
        env: &[(&str, &str)],
    ) -> TestResult<Self> {
        let tmp = Path::new("/tmp").canonicalize()?;
        let dir = tmp.join(format!("tr-{case}-{}", std::process::id()));
        fs::create_dir(&dir)?;
        let (child, endpoint) =
            spawn_child(&dir, overrides, unix, false, env).inspect_err(|_| {
                let _ = fs::remove_dir_all(&dir);
            })?;
        Ok(Self {
            directory: dir,
            endpoint,
            child,
        })
    }

    pub fn signal(&self, signal: Signal) -> TestResult {
        let pid = Pid::from_raw(i32::try_from(self.child.id())?);
        Ok(kill(pid, signal)?)
    }

    pub fn wait(&mut self, deadline: Instant) -> TestResult {
        loop {
            if let Some(status) = self.child.try_wait()? {
                let err = read_stderr(&self.directory);
                assert!(status.success(), "{status}: {}", err.trim());
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(io::Error::other("daemon shutdown deadline expired").into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.directory);
    }
}

trait Stream: std::io::Read + std::io::Write {}
impl<T: std::io::Read + std::io::Write> Stream for T {}

impl Endpoint {
    fn connect(&self) -> io::Result<Box<dyn Stream>> {
        let t = Some(Duration::from_secs(3));
        match self {
            Self::Tcp(a) => {
                let s = TcpStream::connect_timeout(a, Duration::from_millis(200))?;
                s.set_read_timeout(t)
                    .and_then(|()| s.set_write_timeout(t))?;
                Ok(Box::new(s))
            }
            Self::Unix(p) => {
                let s = UnixStream::connect(p)?;
                s.set_read_timeout(t)
                    .and_then(|()| s.set_write_timeout(t))?;
                Ok(Box::new(s))
            }
        }
    }

    pub fn request(
        &self,
        method: &str,
        path: &str,
        host: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> TestResult<Response> {
        let mut stream = self.connect()?;
        // One write: the gate answers 401/403/409 and closes early, so trickled writes risk RST.
        let mut head = format!(
            "{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        );
        for (name, value) in headers {
            head.push_str(&format!("{name}: {value}\r\n"));
        }
        let mut request = format!("{head}\r\n").into_bytes();
        request.extend_from_slice(body);
        stream.write_all(&request)?;
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw)?;
        let split = raw.windows(4).position(|b| b == b"\r\n\r\n");
        let split = split.ok_or_else(|| io::Error::other("incomplete HTTP response headers"))?;
        let (head, body) = raw.split_at(split);
        let headers = std::str::from_utf8(head)?.to_owned();
        let status = headers.split_whitespace().nth(1);
        let status = status
            .ok_or_else(|| io::Error::other("missing HTTP status"))?
            .parse()?;
        let body = body.get(4..).unwrap_or_default().to_vec();
        Ok(Response {
            status,
            headers,
            body,
        })
    }

    pub fn session(&self) -> TestResult<String> {
        let r = self.request("POST", RPC, "localhost", &[], b"")?;
        assert_eq!(r.status, 409);
        let id = r.header(SESSION_ID);
        Ok(id
            .ok_or_else(|| io::Error::other("missing CSRF session"))?
            .into())
    }

    pub fn call(&self, token: &str, value: &Value) -> TestResult<Response> {
        let body = serde_json::to_vec(value)?;
        self.request("POST", RPC, "localhost", &[(SESSION_ID, token)], &body)
    }
}

pub struct Response {
    pub status: u16,
    headers: String,
    pub body: Vec<u8>,
}

impl Response {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name).then_some(value.trim())
        })
    }

    pub fn json(&self) -> TestResult<Value> {
        Ok(serde_json::from_slice(&self.body)?)
    }
}
