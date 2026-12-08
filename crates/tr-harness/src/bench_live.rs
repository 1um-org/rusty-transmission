//! Isolated directories, local-image daemon lifecycle, and bounded RPC.

use std::ffi::OsStr;
use std::fs;
use std::net::SocketAddr;
use std::os::unix::fs::MetadataExt as _;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use bytes::Bytes;
use http::{Request, StatusCode};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::client::conn::http1::{self, SendRequest};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tr_codec::compat::{Style, convert_jsonrpc};
use tr_engine::{EnvMode, spawner::ReactorTasks};

use crate::HarnessError;
use crate::oracle::{BindMount, LaunchOptions, Target};

use super::tracker::daemon_command;
pub(super) use super::tracker::{cleanup, docker};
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

type RpcConn = (SendRequest<Full<Bytes>>, ReactorTasks<()>);

pub(crate) struct Daemon {
    name: String,
    port: SocketAddr,
    nonce: Option<String>,
    id: u64,
    legacy: bool,
    conn: Option<RpcConn>,
}

pub(crate) struct Launch<'a> {
    pub(crate) target: Target,
    pub(crate) image: &'a OsStr,
    pub(crate) platform: &'a str,
    pub(crate) network: &'a str,
    pub(crate) public_swarm: bool,
    pub(crate) seeder: bool,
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
            "download-dir":if launch.seeder || launch.public_swarm {"/downloads/complete"} else {"/tmp"},
            "rpc-bind-address":"0.0.0.0","rpc-port":9091,"rpc-enabled":true,"rpc-authentication-required":false,"rpc-whitelist-enabled":false,
            "rpc-host-whitelist-enabled":false,"dht-enabled":launch.public_swarm,
            "lpd-enabled":false,"port-forwarding-enabled":false,"pex-enabled":launch.public_swarm,
            "download-queue-enabled":false,"seed-queue-enabled":false,"watch-dir-enabled":false,
            "cache-size-mb":4,"preallocation":0,"utp-enabled":launch.public_swarm,
            "speed-limit-up-enabled":launch.seeder,"speed-limit-up":22000,
            "peer-port":51413,"peer-limit-global":if launch.seeder {500} else {220},
            "peer-limit-per-torrent":if launch.public_swarm {50} else if launch.seeder {8} else {2},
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
        let tmpfs = !launch.seeder && !launch.public_swarm;
        let command = daemon_command(launch.target, &options, launch.platform, &uid, env, tmpfs)?;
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
            conn: None,
        };
        daemon.port = super::peers::rpc_endpoint(&daemon.name)?;
        let until = tokio::time::Instant::now() + Duration::from_secs(30);
        loop {
            match daemon
                .call("session_get", json!({"fields":["version"]}))
                .await
            {
                Ok(_) => return Ok(daemon),
                Err(error) if tokio::time::Instant::now() >= until => return Err(error),
                Err(_) => tokio::time::sleep(Duration::from_millis(50)).await,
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
        let (mut status, nonce, mut bytes) = self
            .exchange(body.clone())
            .await
            .map_err(|e| error(format!("{} #{} {method}: {e}", self.name, self.id)))?;
        if status == StatusCode::CONFLICT {
            self.nonce = nonce;
            ensure(self.nonce.is_some(), "RPC challenge omitted its session ID")?;
            (status, _, bytes) = self
                .exchange(body)
                .await
                .map_err(|e| error(format!("{} #{} {method}: {e}", self.name, self.id)))?;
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

    pub(super) fn spawn_exec(
        &self,
        args: &[&str],
        user: Option<&str>,
    ) -> Result<Child, HarnessError> {
        let mut command = Command::new("docker");
        command.args(["exec", "-i"]);
        if let Some(user) = user {
            command.args(["--user", user]);
        }
        command
            .arg(&self.name)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(Into::into)
    }

    pub(crate) fn stop(self) -> Result<Duration, HarnessError> {
        self.stop_with_timeout(10)
    }

    pub(crate) fn stop_with_timeout(mut self, timeout_secs: u64) -> Result<Duration, HarnessError> {
        self.conn = None;
        let timeout = timeout_secs.to_string();
        let start = Instant::now();
        let args = [
            "stop", "--signal", "SIGTERM", "--time", &timeout, &self.name,
        ];
        docker(Command::new("docker").args(args))?;
        let elapsed = start.elapsed();
        let exit = docker(Command::new("docker").args([
            "inspect",
            "--format",
            "{{.State.ExitCode}}",
            &self.name,
        ]))?;
        ensure(
            exit == "0",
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

impl Daemon {
    async fn exchange(
        &mut self,
        body: Bytes,
    ) -> Result<(StatusCode, Option<String>, Bytes), HarnessError> {
        tokio::time::timeout(Duration::from_secs(10), self.exchange_inner(body))
            .await
            .map_err(error)?
    }

    async fn exchange_inner(
        &mut self,
        body: Bytes,
    ) -> Result<(StatusCode, Option<String>, Bytes), HarnessError> {
        for retry in [false, true] {
            if let Some((sender, _)) = self.conn.as_mut()
                && sender.ready().await.is_err()
            {
                self.conn = None;
            }
            if self.conn.is_none() {
                let socket = TcpStream::connect(self.port).await?;
                socket.set_nodelay(true)?;
                let (sender, conn) = http1::handshake(TokioIo::new(socket))
                    .await
                    .map_err(error)?;
                let mut tasks = ReactorTasks::default();
                tasks
                    .spawn(async move {
                        let _ = conn.await;
                    })
                    .map_err(error)?;
                self.conn = Some((sender, tasks));
            }
            let mut req = Request::post("/transmission/rpc")
                .header("host", "localhost")
                .header("content-type", "application/json");
            if let Some(nonce) = &self.nonce {
                req = req.header("x-transmission-session-id", nonce);
            }
            let req = req.body(Full::new(body.clone())).map_err(error)?;
            let Some((sender, _)) = self.conn.as_mut() else {
                continue;
            };
            let response = match sender.send_request(req).await {
                Ok(resp) => resp,
                Err(_) if !retry => {
                    self.conn = None;
                    continue;
                }
                Err(e) => return Err(error(e)),
            };
            let (parts, resp_body) = response.into_parts();
            let token = parts
                .headers
                .get("x-transmission-session-id")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let data = Limited::new(resp_body, 4 * 1024 * 1024)
                .collect()
                .await
                .map_err(error)?
                .to_bytes();
            return Ok((parts.status, token, data));
        }
        Err(error("RPC keep-alive retry exhausted"))
    }
}
