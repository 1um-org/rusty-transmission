//! Isolated Docker pair lifecycle and bounded loopback RPC transport.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write as _;
use std::net::{IpAddr, SocketAddr};
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;
use tr_codec::compat::{Style as WireStyle, convert_outgoing};
use tr_engine::EnvMode;

use crate::HarnessError;
use crate::oracle::{self, BindMount, LaunchOptions, Target};

use super::{Comparison, Inputs, Options, Profile, error};

const RPC_PORT: u16 = 9091;

pub(super) struct Sandbox {
    name: String,
    path: PathBuf,
}

impl Sandbox {
    pub(super) fn create(profile: Profile, group: usize) -> Result<Self, HarnessError> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(error)?
            .as_nanos();
        let name = format!("tr-rpc-{profile:?}-{group}-{}-{nanos}", std::process::id())
            .to_ascii_lowercase();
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

pub(super) struct Container {
    id: String,
}

impl Container {
    pub(super) fn launch(
        sandbox: &Sandbox,
        side: &str,
        group: usize,
        (target, platform): (Target, &str),
        profile: Profile,
        env: &EnvMode,
    ) -> Result<Self, HarnessError> {
        let name = format!("{}-{profile:?}-{group}-{side}", sandbox.name).to_ascii_lowercase();
        let work = sandbox.path.join(&name);
        let (config, downloads) = (work.join("config"), work.join("downloads"));
        for directory in [&work, &config, &downloads] {
            fs::DirBuilder::new().mode(0o700).create(directory)?;
        }
        let mut settings = json!({
            "download_dir": "/downloads", "incomplete_dir": "/downloads/incomplete",
            "watch_dir_enabled": false, "rpc_bind_address": "0.0.0.0", "rpc_port": RPC_PORT,
            "rpc_authentication_required": true, "rpc_username": "rpcdiff",
            "rpc_password": "fixture", "rpc_whitelist_enabled": false,
            "rpc_host_whitelist_enabled": false, "dht_enabled": false, "lpd_enabled": false,
            "pex_enabled": false, "rpc_enabled": true, "port_forwarding_enabled": false,
            "default_trackers": "", "start_added_torrents": false
        });
        convert_outgoing(&mut settings, WireStyle::Tr4);
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(config.join("settings.json"))?
            .write_all(settings.to_string().as_bytes())?;
        let id_meta = fs::metadata(&config)?;
        let user = format!("{}:{}", id_meta.uid(), id_meta.gid());
        let environment = if target == Target::Product && profile == Profile::Strict {
            BTreeMap::from([("TR_PRIVACY_PROFILE".into(), "vpn-strict".into())])
        } else {
            BTreeMap::new()
        };
        let mounts = [("/config", config), ("/downloads", downloads)]
            .into_iter()
            .map(|(dest, source)| BindMount {
                source,
                destination: PathBuf::from(dest),
                read_only: false,
            })
            .collect();
        let options = LaunchOptions {
            name: Some(name.clone()),
            network: Some(sandbox.name.clone()),
            detached: true,
            mounts,
            environment,
            ..LaunchOptions::default()
        };
        match output(launch_command(target, &options, &user, platform, env)?) {
            Ok(id) if id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()) => {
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

    pub(super) fn endpoint(&self) -> Result<SocketAddr, HarnessError> {
        let port = format!("{RPC_PORT}/tcp");
        if let Ok(published) = docker(&["port", &self.id, &port])
            && let Some(first) = published.lines().next()
            && let Ok(addr) = first.trim().parse::<SocketAddr>()
            && addr.ip().is_loopback()
        {
            return Ok(addr);
        }
        let ip_raw = docker(&[
            "inspect",
            "--format",
            "{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}",
            &self.id,
        ])?;
        let ip: IpAddr = ip_raw.trim().parse().map_err(error)?;
        if ip.is_unspecified() || ip.is_multicast() {
            return Err(error("Docker container IP is unusable"));
        }
        Ok(SocketAddr::new(ip, RPC_PORT))
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        cleanup(&["rm", "--force", &self.id]);
    }
}

fn image_platform(target: Target, env: &EnvMode) -> Result<String, HarnessError> {
    let image = target.image(env).to_string_lossy().into_owned();
    let platform = docker(&[
        "image",
        "inspect",
        "--format",
        "{{.Os}}/{{.Architecture}}",
        &image,
    ])?;
    if !platform.contains('/') {
        return Err(error(format!("unexpected Docker platform: {platform}")));
    }
    Ok(platform)
}

pub(super) fn launch_command(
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
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
    ]);
    command.args(base.get_args().skip(1));
    Ok(command)
}

fn docker(args: &[&str]) -> Result<String, HarnessError> {
    let mut cmd = Command::new("docker");
    cmd.args(args);
    output(cmd)
}

fn output(mut command: Command) -> Result<String, HarnessError> {
    let out = command.output()?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(error(format!(
            "Docker exited {}: {}",
            out.status,
            err.trim()
        )));
    }
    Ok(String::from_utf8(out.stdout)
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
    let (tasks, order) =
        super::pool::plan_tasks(&inputs.cases, &options.profiles, options.group.as_deref())?;
    let ref_plat = image_platform(reference, env)?;
    let prod_plat = image_platform(product, env)?;
    let deltas = super::pool::run(&order, super::pool::worker_limit(env), |idx| {
        let task = tasks
            .get(idx)
            .ok_or_else(|| error("RPC task index missing"))?;
        super::pool::execute_group(
            task.group,
            task.group_idx,
            task.profile,
            (reference, &ref_plat),
            (product, &prod_plat),
            env,
        )
    })?;
    let mut comparisons: Vec<_> = options
        .profiles
        .iter()
        .map(|&profile| Comparison::new(inputs, profile, !self_test))
        .collect();
    let mut executed = 0usize;
    for (task, delta) in tasks.iter().zip(deltas) {
        let comparison = comparisons
            .get_mut(task.profile_idx)
            .ok_or_else(|| error("RPC profile index missing"))?;
        for (case, reference, product) in delta {
            comparison.add(case, &reference, &product);
            executed += 1;
        }
    }
    if executed == 0 {
        return Err(error("RPC diff executed 0 cases"));
    }
    let failures: Vec<_> = options
        .profiles
        .iter()
        .zip(comparisons)
        .filter_map(|(&profile, cmp)| {
            cmp.finish(options.group.is_none())
                .err()
                .map(|failure| format!("{profile:?}: {failure}"))
        })
        .collect();
    if failures.is_empty() {
        Ok(())
    } else {
        Err(error(failures.join("\n")))
    }
}
