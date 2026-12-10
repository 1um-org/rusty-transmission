#![forbid(unsafe_code)]

pub mod common;

use std::fs;
use std::io::{self, BufRead as _, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Probe {
    child: Child,
    directory: PathBuf,
}

impl Probe {
    fn start(case: &str, bind: &str, port: u16, credentials: bool) -> io::Result<Self> {
        let directory = std::env::temp_dir().join(format!("tr-h-{case}-{}", std::process::id()));
        fs::create_dir(&directory)?;
        let result = (|| {
            fs::write(
                directory.join("settings.json"),
                json!({"rpc_bind_address": bind, "rpc_port": port, "rpc_url": "/probe"})
                    .to_string(),
            )?;
            let mut command = Command::new(env!("CARGO_BIN_EXE_transmission-daemon"));
            command
                .env_clear()
                .args(["--healthcheck", "-g"])
                .arg(&directory)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if credentials {
                command.env("TR_AUTH", "user:pass");
            }
            command.spawn()
        })();
        match result {
            Ok(child) => Ok(Self { child, directory }),
            Err(error) => {
                let _ = fs::remove_dir_all(&directory);
                Err(error)
            }
        }
    }

    fn finish(&mut self, code: i32) -> TestResult {
        let status = self.child.wait()?;
        let mut diagnostic = String::new();
        if let Some(stderr) = &mut self.child.stderr {
            stderr.read_to_string(&mut diagnostic)?;
        }
        assert_eq!(status.code(), Some(code), "{diagnostic}");
        Ok(())
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.directory);
    }
}

fn accept<T>(mut next: impl FnMut() -> io::Result<T>) -> io::Result<T> {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        match next() {
            Err(error)
                if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            result => return result,
        }
    }
}

const OK_BODY: &str = r#"{"arguments":{},"result":"success"}"#;

fn respond(
    stream: &mut (impl Read + Write),
    status: &str,
    challenge: bool,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let body = if status.starts_with("200") {
        OK_BODY
    } else {
        ""
    };
    respond_body(stream, status, challenge, body)
}

fn respond_body(
    stream: &mut (impl Read + Write),
    status: &str,
    challenge: bool,
    reply_body: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut reader = BufReader::new(stream);
    let mut headers = Vec::new();
    for _ in 0..20 {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line == "\r\n" {
            break;
        }
        headers.push(line.trim_end().to_lowercase());
    }
    assert_eq!(
        headers.first().map(String::as_str),
        Some("post /probe/rpc/ http/1.1")
    );
    let length = headers
        .iter()
        .find_map(|header| header.strip_prefix("content-length:"))
        .ok_or_else(|| io::Error::other("healthcheck sent no content length"))?;
    let mut body = vec![0; length.trim().parse()?];
    reader.read_exact(&mut body)?;
    let body: Value = serde_json::from_slice(&body)?;
    assert_eq!(body.get("method"), Some(&json!("session_get")));

    let session = if challenge {
        "X-Transmission-Session-Id: fixture-token\r\n"
    } else {
        ""
    };
    write!(
        reader.get_mut(),
        "HTTP/1.1 {status}\r\n{session}Content-Length: {}\r\nConnection: close\r\n\r\n{reply_body}",
        reply_body.len()
    )?;
    Ok(headers)
}

#[test]
fn tcp_unauthorized_only_counts_as_alive_without_credentials() -> TestResult {
    for (case, credentials, exit) in [("anonymous", false, 0), ("credentials", true, 1)] {
        let listener = common::bind_test_listener(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        listener.set_nonblocking(true)?;
        let mut probe = Probe::start(case, "0.0.0.0", listener.local_addr()?.port(), credentials)?;
        let (mut stream, _) = accept(|| listener.accept())?;
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        let headers = respond(&mut stream, "401 Unauthorized", false)?;
        assert_eq!(
            headers
                .iter()
                .any(|header| header.starts_with("authorization: basic ")),
            credentials
        );
        probe.finish(exit)?;
    }
    Ok(())
}

#[test]
fn ipv6_host_and_session_challenge_retry() -> TestResult {
    let listener = common::bind_test_listener(IpAddr::V6(Ipv6Addr::LOCALHOST))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let mut probe = Probe::start("v6", "[::1]", port, true)?;
    for (status, challenge) in [("409 Conflict", true), ("200 OK", false)] {
        let (mut stream, _) = accept(|| listener.accept())?;
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        let headers = respond(&mut stream, status, challenge)?;
        assert!(headers.contains(&format!("host: [::1]:{port}")));
        assert!(headers.contains(&"authorization: basic dxnlcjpwyxnz".to_owned()));
        assert_eq!(
            headers.contains(&"x-transmission-session-id: fixture-token".to_owned()),
            !challenge
        );
    }
    probe.finish(0)
}

#[test]
fn unix_rpc_socket_accepts_200() -> TestResult {
    let socket = Path::new("/tmp")
        .canonicalize()?
        .join(format!("tr-h-sock-{}", std::process::id()));
    let listener = UnixListener::bind(&socket)?;
    let result = (|| {
        let mut probe = Probe::start("unix", &format!("unix:{}", socket.display()), 0, false)?;
        listener.set_nonblocking(true)?;
        let (mut stream, _) = accept(|| listener.accept())?;
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        let headers = respond(&mut stream, "200 OK", false)?;
        assert!(headers.contains(&"host: localhost".to_owned()));
        probe.finish(0)
    })();
    fs::remove_file(socket)?;
    result
}

#[test]
fn non_json_or_error_200_body_fails_healthcheck() -> TestResult {
    for (case, body) in [
        ("empty", ""),
        ("html", "<html>ok</html>"),
        ("err", r#"{"result":"error"}"#),
        (
            "v2err",
            r#"{"jsonrpc":"2.0","id":1,"error":{"code":-32603}}"#,
        ),
    ] {
        let listener = common::bind_test_listener(IpAddr::V4(Ipv4Addr::LOCALHOST))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let mut probe = Probe::start(case, "127.0.0.1", port, false)?;
        let (mut stream, _) = accept(|| listener.accept())?;
        stream.set_nonblocking(false)?;
        stream.set_read_timeout(Some(Duration::from_secs(3)))?;
        respond_body(&mut stream, "200 OK", false, body)?;
        probe.finish(1)?;
    }
    Ok(())
}

#[test]
fn ipv6_unspecified_bind_probes_ipv6_loopback() -> TestResult {
    let listener = common::bind_test_listener(IpAddr::V6(Ipv6Addr::LOCALHOST))?;
    listener.set_nonblocking(true)?;
    let port = listener.local_addr()?.port();
    let mut probe = Probe::start("v6any", "::", port, false)?;
    let (mut stream, _) = accept(|| listener.accept())?;
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    let headers = respond(&mut stream, "200 OK", false)?;
    assert!(headers.contains(&format!("host: [::1]:{port}")));
    probe.finish(0)
}
