//! Isolated Docker pair lifecycle and bounded loopback RPC transport.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::net::SocketAddr;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use bytes::Bytes;
use http::Method;
use serde_json::json;
use tr_codec::compat::{Style as WireStyle, convert_outgoing};
use tr_engine::EnvMode;

use crate::HarnessError;
use crate::oracle::{self, BindMount, LaunchOptions, Target};

use super::http::Client;
use super::{Case, Comparison, Inputs, Options, Profile, Style, Transport, error};

const RPC_PORT: u16 = 9091;

struct Sandbox {
    name: String,
    path: PathBuf,
}

impl Sandbox {
    fn create() -> Result<Self, HarnessError> {
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(error)?;
        let name = format!("tr-rpc-{}-{}", std::process::id(), time.as_nanos());
        let path = std::env::temp_dir().canonicalize()?.join(&name);
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        if let Err(error) = docker(&["network", "create", "--internal", &name]) {
            let _ = fs::remove_dir(&path);
            return Err(error);
        }
        Ok(Self { name, path })
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        cleanup(&["network", "rm", &self.name]);
        let _ = fs::remove_dir_all(&self.path);
    }
}

struct Container {
    id: String,
}

impl Container {
    fn launch(
        sandbox: &Sandbox,
        side: &str,
        group: usize,
        target: Target,
        profile: Profile,
        env: &EnvMode,
    ) -> Result<Self, HarnessError> {
        let name = format!("{}-{profile:?}-{group}-{side}", sandbox.name).to_ascii_lowercase();
        let work = sandbox.path.join(&name);
        let config = work.join("config");
        let downloads = work.join("downloads");
        for directory in [&work, &config, &downloads] {
            fs::DirBuilder::new().mode(0o700).create(directory)?;
        }
        let mut settings = json!({
            "download_dir": "/downloads", "incomplete_dir": "/downloads/incomplete",
            "watch_dir_enabled": false, "rpc_bind_address": "0.0.0.0", "rpc_port": RPC_PORT,
            "rpc_authentication_required": true, "rpc_username": "rpcdiff", "rpc_password": "fixture",
            "rpc_whitelist_enabled": false, "rpc_host_whitelist_enabled": false,
            "dht_enabled": false, "lpd_enabled": false, "pex_enabled": false,
            "rpc_enabled": true,
            "port_forwarding_enabled": false, "default_trackers": "", "start_added_torrents": false
        });
        convert_outgoing(&mut settings, WireStyle::Tr4);
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(config.join("settings.json"))?
            .write_all(settings.to_string().as_bytes())?;
        let identity = fs::metadata(&config)?;
        let user = format!("{}:{}", identity.uid(), identity.gid());
        let environment = if target == Target::Product && profile == Profile::Strict {
            BTreeMap::from([("TR_PRIVACY_PROFILE".into(), "vpn-strict".into())])
        } else {
            BTreeMap::new()
        };
        let options = LaunchOptions {
            name: Some(name.clone()),
            network: Some(sandbox.name.clone()),
            detached: true,
            mounts: [("/config", config), ("/downloads", downloads)]
                .into_iter()
                .map(|(target, source)| BindMount {
                    source,
                    destination: PathBuf::from(target),
                    read_only: false,
                })
                .collect(),
            environment,
            ..LaunchOptions::default()
        };
        let command = launch_command(target, &options, &user, env)?;
        match output(command) {
            Ok(id) if id.len() == 64 && id.bytes().all(|byte| byte.is_ascii_hexdigit()) => {
                Ok(Self { id })
            }
            result => {
                cleanup(&["rm", "--force", &name]);
                Err(result
                    .err()
                    .unwrap_or_else(|| error("Docker did not return a container ID")))
            }
        }
    }

    fn endpoint(&self) -> Result<SocketAddr, HarnessError> {
        let port = format!("{RPC_PORT}/tcp");
        let address = docker(&["port", &self.id, &port])?;
        let address: SocketAddr = address.parse().map_err(error)?;
        if !address.ip().is_loopback() {
            return Err(error("Docker published RPC outside loopback"));
        }
        Ok(address)
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        cleanup(&["rm", "--force", &self.id]);
    }
}

pub(super) fn launch_command(
    target: Target,
    options: &LaunchOptions,
    user: &str,
    env: &EnvMode,
) -> Result<Command, HarnessError> {
    let base = oracle::command(target, options, env)?;
    let platform = match target {
        Target::Product => "linux/amd64",
        Target::Reference | Target::Port => "linux/arm64",
    };
    let mut command = Command::new(base.get_program());
    command.args([
        "run",
        "--platform",
        platform,
        "--user",
        user,
        "--publish",
        "127.0.0.1::9091",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
    ]);
    command.args(base.get_args().skip(1));
    Ok(command)
}

fn docker(args: &[&str]) -> Result<String, HarnessError> {
    let mut command = Command::new("docker");
    command.args(args);
    output(command)
}

fn output(mut command: Command) -> Result<String, HarnessError> {
    let output = command.output()?;
    if !output.status.success() {
        return Err(error(format!(
            "Docker exited {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    Ok(String::from_utf8(output.stdout)
        .map_err(error)?
        .trim()
        .to_owned())
}

fn cleanup(args: &[&str]) {
    let _ = Command::new("docker")
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub(super) fn run(inputs: &Inputs, options: &Options, env: &EnvMode) -> Result<(), HarnessError> {
    let self_test = env.var("SELF").as_deref() == Some("1");
    let reference = if options.port {
        Target::Port
    } else {
        Target::Reference
    };
    let product = if self_test {
        reference
    } else {
        Target::Product
    };
    let sandbox = Sandbox::create()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let mut failures = Vec::new();
    for &profile in &options.profiles {
        let mut comparison = Comparison::new(inputs, profile, !self_test);
        for (index, group) in inputs.cases.chunk_by(|a, b| a.group == b.group).enumerate() {
            let left = Container::launch(&sandbox, "reference", index, reference, profile, env)?;
            let right = Container::launch(&sandbox, "product", index, product, profile, env)?;
            runtime.block_on(compare_group(
                group,
                &mut comparison,
                left.endpoint()?,
                right.endpoint()?,
            ))?;
        }
        if let Err(failure) = comparison.finish() {
            failures.push(format!("{profile:?}: {failure}"));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(error(failures.join("\n")))
    }
}

async fn compare_group(
    group: &[Case],
    comparison: &mut Comparison<'_>,
    left: SocketAddr,
    right: SocketAddr,
) -> Result<(), HarnessError> {
    let (mut left, mut right) = (Client::new(left), Client::new(right));
    tokio::try_join!(left.ready(), right.ready())?;
    for case in group {
        let mut payload = case.request.clone();
        if case.style == Style::Legacy {
            convert_outgoing(&mut payload, WireStyle::Tr4);
        }
        let (method, path) = match case.transport {
            Some(Transport::Options) => (Method::OPTIONS, "/transmission/rpc"),
            Some(Transport::Head) => (Method::HEAD, "/transmission/rpc"),
            Some(Transport::Get) => (Method::GET, "/transmission/web/missing"),
            None => (Method::POST, "/transmission/rpc"),
        };
        let bytes = if method == Method::POST {
            Bytes::from(serde_json::to_vec(&payload).map_err(error)?)
        } else {
            Bytes::new()
        };
        let (reference, product) = tokio::try_join!(
            left.request(&method, path, bytes.clone()),
            right.request(&method, path, bytes)
        )
        .map_err(|failure| error(format!("{}/{}: {failure}", case.group, case.id)))?;
        comparison.add(case, &reference, &product);
    }
    Ok(())
}
