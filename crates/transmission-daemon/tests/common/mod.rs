#![forbid(unsafe_code)]

use std::fs;
use std::io::{self, Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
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
        match Self::spawn(&directory, overrides, unix, env) {
            Ok(daemon) => Ok(daemon),
            Err(error) => {
                let _ = fs::remove_dir_all(&directory);
                Err(error)
            }
        }
    }

    fn spawn(
        directory: &Path,
        overrides: &Value,
        unix: bool,
        env: &[(&str, &str)],
    ) -> TestResult<Self> {
        let endpoint = if unix {
            Endpoint::Unix(directory.join("rpc"))
        } else {
            Endpoint::Tcp(TcpListener::bind("127.0.0.1:0")?.local_addr()?)
        };
        let (bind, port) = match &endpoint {
            Endpoint::Tcp(addr) => (addr.ip().to_string(), addr.port()),
            Endpoint::Unix(path) => (format!("unix:{}", path.display()), 0),
        };
        let mut settings = json!({
            "rpc_bind_address": bind, "rpc_port": port,
            "download_dir": directory, "peer_port": 0,
            "bind_address_ipv4": "127.0.0.1", "bind_address_ipv6": "::1",
            "dht_enabled": false, "lpd_enabled": false, "port_forwarding_enabled": false,
            "watch_dir_enabled": false
        });
        if let (Some(settings), Some(overrides)) = (settings.as_object_mut(), overrides.as_object())
        {
            settings.extend(overrides.clone());
        }
        fs::write(directory.join("settings.json"), settings.to_string())?;
        let child = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"))
            .env_clear()
            .envs(env.iter().copied())
            .args(["-f", "-g"])
            .arg(directory)
            .arg("-x")
            .arg(directory.join("daemon.pid"))
            .arg("--logfile")
            .arg(directory.join("daemon.log"))
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut daemon = Self {
            directory: directory.into(),
            endpoint,
            child,
        };
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            if daemon
                .endpoint
                .request("POST", RPC, "localhost", &[], b"")
                .is_ok()
            {
                return Ok(daemon);
            }
            if let Some(status) = daemon.child.try_wait()? {
                let mut message = String::new();
                if let Some(stderr) = &mut daemon.child.stderr {
                    stderr.read_to_string(&mut message)?;
                }
                return Err(io::Error::other(format!("daemon exited {status}: {message}")).into());
            }
            if Instant::now() >= deadline {
                return Err(io::Error::other("RPC did not listen within five seconds").into());
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn signal(&self, signal: Signal) -> TestResult {
        kill(Pid::from_raw(i32::try_from(self.child.id())?), signal)?;
        Ok(())
    }

    pub fn wait(&mut self, deadline: Instant) -> TestResult {
        loop {
            if let Some(status) = self.child.try_wait()? {
                let mut message = String::new();
                if let Some(stderr) = &mut self.child.stderr {
                    stderr.read_to_string(&mut message)?;
                }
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
        let timeout = Some(Duration::from_secs(3));
        match self {
            Self::Tcp(addr) => {
                let stream = TcpStream::connect_timeout(addr, Duration::from_millis(200))?;
                stream.set_read_timeout(timeout)?;
                stream.set_write_timeout(timeout)?;
                Ok(Box::new(stream))
            }
            Self::Unix(path) => {
                let stream = UnixStream::connect(path)?;
                stream.set_read_timeout(timeout)?;
                stream.set_write_timeout(timeout)?;
                Ok(Box::new(stream))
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
        head.push_str("\r\n");
        let mut request = head.into_bytes();
        request.extend_from_slice(body);
        stream.write_all(&request)?;
        let mut response = Vec::new();
        stream.read_to_end(&mut response)?;
        let split = response
            .windows(4)
            .position(|bytes| bytes == b"\r\n\r\n")
            .ok_or_else(|| io::Error::other("incomplete HTTP response headers"))?;
        let (head, body) = response.split_at(split);
        let headers = std::str::from_utf8(head)?.to_owned();
        let status = headers
            .split_whitespace()
            .nth(1)
            .ok_or_else(|| io::Error::other("missing HTTP status"))?
            .parse()?;
        Ok(Response {
            status,
            headers,
            body: body.iter().skip(4).copied().collect(),
        })
    }

    pub fn session(&self) -> TestResult<String> {
        let response = self.request("POST", RPC, "localhost", &[], b"")?;
        assert_eq!(response.status, 409);
        Ok(response
            .header(SESSION_ID)
            .ok_or_else(|| io::Error::other("missing CSRF session"))?
            .into())
    }

    pub fn call(&self, token: &str, value: &Value) -> TestResult<Response> {
        self.request(
            "POST",
            RPC,
            "localhost",
            &[(SESSION_ID, token)],
            &serde_json::to_vec(value)?,
        )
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
