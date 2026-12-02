//! Isolated directories, local-image daemon lifecycle, and bounded RPC.

use std::ffi::OsStr;
use std::fs;
use std::net::SocketAddr;
use std::os::unix::fs::MetadataExt as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use bytes::Bytes;
use http::{Request, StatusCode};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tr_codec::compat::{Style, convert_jsonrpc};
use tr_engine::EnvMode;

use crate::HarnessError;
use crate::oracle::{self, BindMount, LaunchOptions, Target};

use super::{RunDirectory, ensure, error};

pub(crate) fn native_platform() -> Result<&'static str, HarnessError> {
    let (platform, arm) = match std::env::consts::ARCH {
        "x86_64" => ("linux/amd64", false),
        "aarch64" => ("linux/arm64", true),
        _ => return Err(error("daemon comparison requires native amd64 or arm64")),
    };
    let server =
        docker(Command::new("docker").args(["info", "--format", "{{.OSType}} {{.Architecture}}"]))?;
    let valid = if arm {
        matches!(server.as_str(), "linux aarch64" | "linux arm64")
    } else {
        matches!(server.as_str(), "linux x86_64" | "linux amd64")
    };
    ensure(
        valid,
        format!("Docker server {server} does not match host {platform}"),
    )?;
    Ok(platform)
}

pub(crate) struct Daemon {
    name: String,
    port: SocketAddr,
    nonce: Option<String>,
    id: u64,
    legacy: bool,
}

pub(crate) struct Launch<'a> {
    pub(crate) target: Target,
    pub(crate) image: &'a OsStr,
    pub(crate) platform: &'a str,
    pub(crate) network: &'a str,
    pub(crate) public_swarm: bool,
}

impl Daemon {
    pub(crate) async fn start(
        directory: &RunDirectory,
        launch: Launch<'_>,
        env: &EnvMode,
    ) -> Result<Self, HarnessError> {
        let config = directory.path().join("config");
        let downloads = directory.path().join("downloads");
        fs::create_dir_all(downloads.join("complete"))?;
        fs::create_dir_all(&config)?;
        let settings = json!({
            "download-dir":"/downloads/complete","rpc-bind-address":"0.0.0.0","rpc-port":9091,
            "rpc-enabled":true,"rpc-authentication-required":false,"rpc-whitelist-enabled":false,
            "rpc-host-whitelist-enabled":false,"dht-enabled":launch.public_swarm,
            "lpd-enabled":false,"port-forwarding-enabled":false,"pex-enabled":launch.public_swarm,
            "download-queue-enabled":false,"seed-queue-enabled":false,"watch-dir-enabled":false,
            "cache-size-mb":4,
            "peer-port":51413,"peer-limit-global":200,
            "peer-limit-per-torrent":if launch.public_swarm {50} else {2},
            "encryption":if launch.public_swarm {1} else {0}
        });
        fs::write(config.join("settings.json"), settings.to_string())?;
        let name = directory.name()?.to_owned();
        let identity = fs::metadata(directory.path())?;
        let uid = format!("{}:{}", identity.uid(), identity.gid());
        let options = LaunchOptions {
            image: Some(launch.image.to_owned()),
            name: Some(name.clone()),
            network: Some(launch.network.to_owned()),
            detached: true,
            mounts: [("/config", config), ("/downloads", downloads)]
                .into_iter()
                .map(|(destination, source)| BindMount {
                    source,
                    destination: destination.into(),
                    read_only: false,
                })
                .collect(),
            ..LaunchOptions::default()
        };
        let command = daemon_command(launch.target, &options, launch.platform, &uid, env)?;
        if let Err(error) = docker(&mut { command }) {
            cleanup(&["rm", "-f", &name]);
            return Err(error);
        }
        let mut daemon = Self {
            name,
            port: SocketAddr::from(([127, 0, 0, 1], 0)),
            nonce: None,
            id: 0,
            legacy: launch.target == Target::Reference,
        };
        daemon.port = docker(Command::new("docker").args(["port", &daemon.name, "9091/tcp"]))?
            .parse()
            .map_err(error)?;
        ensure(
            daemon.port.ip().is_loopback(),
            "daemon published RPC outside loopback",
        )?;
        let until = tokio::time::Instant::now() + Duration::from_secs(30);
        loop {
            match daemon
                .call("session_get", json!({"fields":["version"]}))
                .await
            {
                Ok(_) => return Ok(daemon),
                Err(error) if tokio::time::Instant::now() >= until => return Err(error),
                Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
            }
        }
    }

    pub(crate) async fn call(&mut self, method: &str, args: Value) -> Result<Value, HarnessError> {
        self.id += 1;
        let mut request = json!({"jsonrpc":"2.0","method":method,"params":args,"id":self.id});
        if self.legacy {
            request = convert_jsonrpc(request, Style::Tr4).map_err(error)?;
        }
        let body = Bytes::from(serde_json::to_vec(&request).map_err(error)?);
        let (mut status, nonce, mut bytes) =
            exchange(self.port, self.nonce.as_deref(), body.clone()).await?;
        if status == StatusCode::CONFLICT {
            self.nonce = nonce;
            ensure(self.nonce.is_some(), "RPC challenge omitted its session ID")?;
            (status, _, bytes) = exchange(self.port, self.nonce.as_deref(), body).await?;
        }
        ensure(
            status == StatusCode::OK,
            format!("{method} returned {status}"),
        )?;
        let mut response: Value = serde_json::from_slice(&bytes).map_err(error)?;
        if self.legacy {
            response = convert_jsonrpc(response, Style::Tr5).map_err(error)?;
        }
        ensure(
            response.get("id").and_then(Value::as_u64) == Some(self.id),
            "RPC ID mismatch",
        )?;
        response
            .get("result")
            .cloned()
            .ok_or_else(|| error(format!("{method}: {response}")))
    }

    pub(super) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn exec(&self, args: &[&str], user: Option<&str>) -> Result<String, HarnessError> {
        let mut command = Command::new("docker");
        command.arg("exec");
        if let Some(user) = user {
            command.args(["--user", user]);
        }
        docker(command.arg(&self.name).args(args))
    }

    pub(crate) fn stop(self) -> Result<Duration, HarnessError> {
        let start = Instant::now();
        docker(
            Command::new("docker").args(["stop", "--signal", "SIGTERM", "--time", "8", &self.name]),
        )?;
        let elapsed = start.elapsed();
        let exit = docker(Command::new("docker").args([
            "inspect",
            "--format",
            "{{.State.ExitCode}}",
            &self.name,
        ]))?;
        ensure(
            exit == "0" && elapsed <= Duration::from_secs(8),
            format!("{} exit {exit} in {elapsed:?}", self.name),
        )?;
        Ok(elapsed)
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        cleanup(&["rm", "-f", &self.name]);
    }
}

fn daemon_command(
    target: Target,
    options: &LaunchOptions,
    platform: &str,
    uid: &str,
    env: &EnvMode,
) -> Result<Command, HarnessError> {
    let base = oracle::command(target, options, env)?;
    let mut run = Command::new(base.get_program());
    run.args([
        "run",
        "--platform",
        platform,
        "--cpus",
        "2",
        "--memory",
        "2048m",
        "--user",
        uid,
        "--publish",
        "127.0.0.1::9091",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges",
    ]);
    run.args(base.get_args().skip(1).filter(|arg| *arg != "--rm"));
    Ok(run)
}

pub(super) fn docker(command: &mut Command) -> Result<String, HarnessError> {
    let output = command.output()?;
    ensure(
        output.status.success(),
        format!(
            "Docker {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ),
    )?;
    Ok(String::from_utf8(output.stdout)
        .map_err(error)?
        .trim()
        .to_owned())
}

pub(super) fn cleanup(args: &[&str]) {
    let _ = Command::new("docker")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

async fn exchange(
    endpoint: SocketAddr,
    session: Option<&str>,
    body: Bytes,
) -> Result<(StatusCode, Option<String>, Bytes), HarnessError> {
    tokio::time::timeout(Duration::from_secs(4), async {
        let socket = TcpStream::connect(endpoint).await?;
        let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(socket))
            .await
            .map_err(error)?;
        let mut request = Request::post("/transmission/rpc")
            .header("host", "localhost")
            .header("content-type", "application/json");
        if let Some(nonce) = session {
            request = request.header("x-transmission-session-id", nonce);
        }
        let request = request.body(Full::new(body)).map_err(error)?;
        let body = async {
            let response = sender.send_request(request).await.map_err(error)?;
            let (parts, body) = response.into_parts();
            let token = parts
                .headers
                .get("x-transmission-session-id")
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            let data = Limited::new(body, 4 * 1024 * 1024)
                .collect()
                .await
                .map_err(error)?
                .to_bytes();
            Ok((parts.status, token, data))
        };
        tokio::pin!(body);
        tokio::select! {
            biased;
            result = &mut body => result,
            result = conn => { result.map_err(error)?; body.await }
        }
    })
    .await
    .map_err(error)?
}
