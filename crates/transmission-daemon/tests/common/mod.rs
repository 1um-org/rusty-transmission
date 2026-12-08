#![forbid(unsafe_code)]

use std::collections::hash_map::RandomState;
use std::fs;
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
    const BASE: u16 = 20_000;
    const SPAN: u16 = 11_999;
    let start = (RandomState::new().hash_one(std::process::id()) % u64::from(SPAN)) as u16;
    for offset in 0..SPAN {
        match TcpListener::bind(SocketAddr::new(ip, BASE + (start + offset) % SPAN)) {
            Ok(listener) => return Ok(listener),
            Err(err) if err.kind() == io::ErrorKind::AddrInUse => continue,
            Err(err) => return Err(err),
        }
    }
    Err(io::Error::new(io::ErrorKind::AddrInUse, "no free port"))
}

pub fn pick_test_addr(v6: bool) -> io::Result<SocketAddr> {
    const V4: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);
    const V6: IpAddr = IpAddr::V6(Ipv6Addr::LOCALHOST);
    bind_test_listener(if v6 { V6 } else { V4 })?.local_addr()
}

fn read_stderr(child: &mut Child) -> io::Result<String> {
    let mut message = String::new();
    if let Some(stderr) = &mut child.stderr {
        stderr.read_to_string(&mut message)?;
    }
    Ok(message)
}

fn started_count(dir: &Path) -> usize {
    fs::read_to_string(dir.join("daemon.log"))
        .map_or(0, |log| log.matches("Transmission session started").count())
}

fn wait_rpc_ready(child: &mut Child, dir: &Path, prev: usize, ep: &Endpoint) -> TestResult<bool> {
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        if let Some(status) = child.try_wait()? {
            let msg = read_stderr(child)?;
            if msg.to_ascii_lowercase().contains("address already in use") {
                return Ok(false);
            }
            return Err(io::Error::other(format!("daemon exited {status}: {msg}")).into());
        }
        if started_count(dir) > prev
            && ep.request("POST", RPC, "localhost", &[], b"").is_ok()
            && child.try_wait()?.is_none()
        {
            return Ok(true);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(io::Error::other("RPC did not listen within eight seconds").into());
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
    for _ in 0..if unix { 1 } else { BIND_ATTEMPTS } {
        let (ep, bind, port) = if unix {
            let p = dir.join("rpc");
            (
                Endpoint::Unix(p.clone()),
                format!("unix:{}", p.display()),
                0,
            )
        } else {
            let a = pick_test_addr(v6)?;
            (Endpoint::Tcp(a), a.ip().to_string(), a.port())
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
        let prev = started_count(dir);
        let mut child = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
            .env_clear()
            .envs(env.iter().copied())
            .args(["-f", "-g"])
            .arg(dir)
            .arg("-x")
            .arg(dir.join("daemon.pid"))
            .arg("--logfile")
            .arg(dir.join("daemon.log"))
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        if wait_rpc_ready(&mut child, dir, prev, &ep)? {
            return Ok((child, ep));
        }
    }
    Err(io::Error::other("RPC bind failed: Address already in use after retries").into())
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
        let directory = Path::new("/tmp")
            .canonicalize()?
            .join(format!("tr-{case}-{}", std::process::id()));
        fs::create_dir(&directory)?;
        let (child, endpoint) =
            spawn_child(&directory, overrides, unix, false, env).inspect_err(|_| {
                let _ = fs::remove_dir_all(&directory);
            })?;
        Ok(Self {
            directory,
            endpoint,
            child,
        })
    }

    pub fn signal(&self, signal: Signal) -> TestResult {
        kill(Pid::from_raw(i32::try_from(self.child.id())?), signal)?;
        Ok(())
    }

    pub fn wait(&mut self, deadline: Instant) -> TestResult {
        loop {
            if let Some(status) = self.child.try_wait()? {
                let message = read_stderr(&mut self.child)?;
                assert!(status.success(), "{status}: {message}");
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
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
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
        // One write: the gate answers 401/403/409 before reading the body and closes, so a
        // request trickled out in pieces can hit a closed socket and lose the response (RST).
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
        let split = raw
            .windows(4)
            .position(|b| b == b"\r\n\r\n")
            .ok_or_else(|| io::Error::other("incomplete HTTP response headers"))?;
        let (head, body) = raw.split_at(split);
        let headers = std::str::from_utf8(head)?.to_owned();
        let status = headers
            .split_whitespace()
            .nth(1)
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
        Ok(r.header(SESSION_ID)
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
