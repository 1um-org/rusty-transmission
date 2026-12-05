//! Run the staged disk cases against already-built local images.

use std::collections::BTreeMap;
use std::fs;
use std::net::{IpAddr, SocketAddr};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use http::{Request, StatusCode};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tr_engine::EnvMode;

use crate::HarnessError;
use crate::oracle::{self, BindMount, LaunchOptions, Target};

use super::{ensure, failure};

const IP_FMT: &str = "{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}";

pub(super) struct Sandbox {
    pub(super) root: PathBuf,
    network: String,
    reference_platform: String,
    product_platform: String,
}

impl Sandbox {
    pub(super) fn start(profile: &str, env: &EnvMode) -> Result<Self, HarnessError> {
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(failure)?;
        let network = format!(
            "tr-disk-{profile}-{}-{}",
            std::process::id(),
            time.as_nanos()
        );
        let reference_platform = super::platform::image_platform(Target::Reference, env)?;
        let product_platform = super::platform::image_platform(Target::Product, env)?;
        let root = std::env::temp_dir().canonicalize()?.join(&network);
        fs::DirBuilder::new().mode(0o700).create(&root)?;
        if let Err(error) = docker(&["network", "create", "--internal", &network]) {
            let _ = fs::remove_dir(&root);
            return Err(error);
        }
        Ok(Self {
            root,
            network,
            reference_platform,
            product_platform,
        })
    }

    fn platform(&self, target: Target) -> &str {
        match target {
            Target::Reference | Target::Port => &self.reference_platform,
            Target::Product => &self.product_platform,
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = docker(&["network", "rm", &self.network]);
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub(super) struct Daemon {
    name: String,
}

impl Daemon {
    pub(super) fn start(
        sandbox: &Sandbox,
        stage: &Path,
        target: Target,
        strict: bool,
        env: &EnvMode,
    ) -> Result<Self, HarnessError> {
        let tag = stage
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| failure("disk stage has no name"))?;
        let name = format!("{}-{tag}", sandbox.network);
        let environment = if strict && target == Target::Product {
            BTreeMap::from([("TR_PRIVACY_PROFILE".into(), "vpn-strict".into())])
        } else {
            BTreeMap::new()
        };
        let options = LaunchOptions {
            name: Some(name.clone()),
            network: Some(sandbox.network.clone()),
            detached: true,
            environment,
            mounts: [("config", "/config"), ("downloads", "/downloads")]
                .into_iter()
                .map(|(from, to)| BindMount {
                    source: stage.join(from),
                    destination: to.into(),
                    read_only: false,
                })
                .collect(),
            ..LaunchOptions::default()
        };
        let stat = fs::metadata(stage)?;
        let user = format!("{}:{}", stat.uid(), stat.gid());
        let platform = sandbox.platform(target).to_owned();
        if let Err(error) = output(command(target, &options, &user, &platform, env)?) {
            let _ = docker(&["rm", "--force", &name]);
            return Err(error);
        }
        Ok(Self { name })
    }

    pub(super) fn connect(&self) -> Result<Rpc, HarnessError> {
        let mut rpc = Rpc {
            endpoint: container_endpoint(&self.name)?,
            id: 0,
            token: None,
            runtime: tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?,
        };
        let deadline = Instant::now() + Duration::from_secs(20);
        loop {
            match rpc.call("session_get", json!({"fields":["rpc_version"]})) {
                Ok(_) => return Ok(rpc),
                Err(error) if Instant::now() >= deadline => return Err(error),
                Err(_) => std::thread::sleep(Duration::from_millis(30)),
            }
        }
    }

    pub(super) fn stop(self) -> Result<(), HarnessError> {
        let deadline = Instant::now() + Duration::from_secs(8);
        docker(&["stop", "--signal", "SIGTERM", "--time", "8", &self.name])?;
        ensure(
            Instant::now() <= deadline,
            format!("{} exceeded SIGTERM deadline", self.name),
        )?;
        ensure(
            docker(&["inspect", "--format", "{{.State.ExitCode}}", &self.name])? == "0",
            format!("{} did not exit cleanly", self.name),
        )
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = docker(&["rm", "--force", &self.name]);
    }
}

pub(super) fn command(
    target: Target,
    options: &LaunchOptions,
    user: &str,
    platform: &str,
    env: &EnvMode,
) -> Result<Command, HarnessError> {
    let base = oracle::command(target, options, env)?;
    let mut command = Command::new(base.get_program());
    command.args([
        "run",
        "--platform",
        platform,
        "--user",
        user,
        "--publish",
        "127.0.0.1::9091",
    ]);
    command.args(["--cap-drop=ALL", "--security-opt=no-new-privileges"]);
    // Keep the stopped container until its exit status has been checked.
    command.args(base.get_args().skip(1).filter(|arg| *arg != "--rm"));
    Ok(command)
}

pub(super) struct Rpc {
    endpoint: SocketAddr,
    id: u64,
    token: Option<String>,
    runtime: tokio::runtime::Runtime,
}

impl Rpc {
    pub(super) fn call(&mut self, method: &str, params: Value) -> Result<Value, HarnessError> {
        self.id += 1;
        let request = json!({"jsonrpc":"2.0", "method":method, "params":params, "id":self.id});
        let body = Bytes::from(serde_json::to_vec(&request).map_err(failure)?);
        let (mut status, mut token, mut bytes) =
            self.runtime.block_on(self.exchange(body.clone()))?;
        if status == StatusCode::CONFLICT {
            self.token = token.take();
            ensure(self.token.is_some(), "missing RPC session token")?;
            (status, _, bytes) = self.runtime.block_on(self.exchange(body))?;
        }
        ensure(
            status == StatusCode::OK,
            format!("{method} returned {status}"),
        )?;
        let reply: Value = serde_json::from_slice(&bytes).map_err(failure)?;
        ensure(
            reply.get("id").and_then(Value::as_u64) == Some(self.id),
            "RPC id mismatch",
        )?;
        reply
            .get("result")
            .cloned()
            .ok_or_else(|| failure(format!("{method}: {reply}")))
    }

    async fn exchange(
        &self,
        body: Bytes,
    ) -> Result<(StatusCode, Option<String>, Bytes), HarnessError> {
        tokio::time::timeout(Duration::from_secs(4), async {
            let socket = TcpStream::connect(self.endpoint).await?;
            let (mut sender, connection) =
                hyper::client::conn::http1::handshake(TokioIo::new(socket))
                    .await
                    .map_err(failure)?;
            let mut request = Request::post("/transmission/rpc")
                .header("host", "localhost")
                .header("content-type", "application/json")
                .header("authorization", "Basic ZGlza2NvbXBhdDpmaXh0dXJl");
            if let Some(token) = &self.token {
                request = request.header("x-transmission-session-id", token);
            }
            let request = request.body(Full::new(body)).map_err(failure)?;
            let read = async {
                let response = sender.send_request(request).await.map_err(failure)?;
                let (parts, body) = response.into_parts();
                let token = parts
                    .headers
                    .get("x-transmission-session-id")
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned);
                let bytes = Limited::new(body, 2 * 1024 * 1024)
                    .collect()
                    .await
                    .map_err(failure)?
                    .to_bytes();
                Ok((parts.status, token, bytes))
            };
            tokio::pin!(read);
            tokio::select! {
                biased;
                reply = &mut read => reply,
                result = connection => { result.map_err(failure)?; read.await }
            }
        })
        .await
        .map_err(failure)?
    }
}

fn container_endpoint(name: &str) -> Result<SocketAddr, HarnessError> {
    if let Ok(raw) = docker(&["port", name, "9091/tcp"])
        && let Some(first) = raw.lines().next()
        && let Ok(addr) = first.trim().parse::<SocketAddr>()
    {
        ensure(addr.ip().is_loopback(), "disk RPC must stay on loopback")?;
        return Ok(addr);
    }
    let raw = docker(&["inspect", "--format", IP_FMT, name])?;
    let ip: IpAddr = raw.trim().parse().map_err(failure)?;
    ensure(
        !ip.is_unspecified() && !ip.is_multicast(),
        "bad container IP",
    )?;
    Ok(SocketAddr::new(ip, 9091))
}

pub(super) fn docker(args: &[&str]) -> Result<String, HarnessError> {
    let mut cmd = Command::new("docker");
    cmd.args(args);
    output(cmd)
}

fn output(mut command: Command) -> Result<String, HarnessError> {
    let result = command.output()?;
    let stderr = String::from_utf8_lossy(&result.stderr);
    ensure(
        result.status.success(),
        format!("Docker exited {}: {}", result.status, stderr.trim()),
    )?;
    let stdout = String::from_utf8(result.stdout).map_err(failure)?;
    Ok(stdout.trim().to_owned())
}
