//! Scope Docker operations to a uniquely named internal Compose project.
use std::ffi::OsStr;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use tr_codec::compat::{Style, convert_outgoing};

use super::matrix::Node;
use super::{Data, Result, ensure, fail, fixture};
const WORKER: &str = "/tmp/tr-harness";
pub(super) const DOWNLOADS: &str = "/downloads/complete";
const STOP: Duration = Duration::from_secs(8);
pub(super) struct Swarm {
    name: String,
    compose_file: PathBuf,
    platform: String,
    work: PathBuf,
    fixture: String,
    pub(super) subnet: u8,
    daemons: Vec<(Node, String)>,
    finished: bool,
}

impl Swarm {
    pub(super) fn setup(
        name: &str,
        work: &Path,
        nodes: impl IntoIterator<Item = Node>,
        subnet: u8,
    ) -> Result<Self> {
        let platform =
            std::env::var("TR_SWARM_HELPER_PLATFORM").unwrap_or_else(|_| "linux/arm64".into());
        let fallback =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/tr-harness-arm64");
        let worker = std::env::var_os("TR_HARNESS_LINUX").map_or_else(
            || {
                std::env::current_exe()
                    .ok()
                    .filter(|exe| validate_worker(exe, &platform).is_ok() || !fallback.is_file())
                    .unwrap_or(fallback)
            },
            PathBuf::from,
        );
        validate_worker(&worker, &platform)?;
        let compose_file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docker/swarm/compose.yaml")
            .canonicalize()?;
        let mut swarm = Self {
            name: name.to_owned(),
            compose_file,
            platform,
            work: work.to_owned(),
            fixture: String::new(),
            subnet,
            daemons: Vec::new(),
            finished: false,
        };
        let mut services = vec!["fixture"];
        let nodes: Vec<_> = nodes.into_iter().collect();
        for &node in &nodes {
            if !services.contains(&node.service()) {
                services.push(node.service());
            }
        }
        checked(
            "compose up",
            swarm
                .compose()
                .args(["up", "--no-start", "--pull", "never"])
                .args(&services)
                .output()?,
        )?;
        swarm.fixture = swarm.id("fixture")?;
        copy(&worker, format!("{}:{WORKER}", swarm.fixture))?;
        copy(work, format!("{}:/tmp/swarm", swarm.fixture))?;
        for node in nodes {
            if !swarm.daemons.iter().any(|(existing, _)| *existing == node) {
                swarm.daemons.push((node, swarm.id(node.service())?));
            }
        }
        docker(&["start", &swarm.fixture])?;
        Ok(swarm)
    }

    fn compose(&self) -> Command {
        let mut cmd = Command::new("docker");
        cmd.arg("compose")
            .arg("-f")
            .arg(&self.compose_file)
            .args(["-p", &self.name])
            .env("TR_SWARM_HELPER_PLATFORM", &self.platform)
            .env("TR_SWARM_SUBNET", subnet_string(self.subnet));
        cmd
    }

    fn down(&self) -> io::Result<Output> {
        self.compose()
            .args(["down", "--volumes", "--remove-orphans"])
            .output()
    }

    fn id(&self, service: &str) -> Result<String> {
        let out = self
            .compose()
            .args(["ps", "--all", "--quiet", service])
            .output()?;
        let id = as_text(checked("compose ps", out)?)?;
        ensure(!id.is_empty(), format!("missing Compose service {service}"))?;
        Ok(id)
    }

    pub(super) fn stage(
        &self,
        node: Node,
        mut settings: Value,
        data: Option<&Data>,
        bootstrap: Option<&str>,
    ) -> Result<()> {
        let config = self.work.join(format!("{}.json", node.service()));
        convert_outgoing(&mut settings, Style::Tr4);
        let raw = serde_json::to_vec(&settings).map_err(io::Error::other)?;
        fs::write(&config, raw)?;
        self.push(node, &config, "/config/settings.json")?;
        if let Some(source) = bootstrap {
            let path = self.work.join("bootstrap");
            fs::write(&path, source)?;
            self.push(node, &path, "/config/dht.bootstrap")?;
        }
        if data.is_some() {
            self.push(node, &self.work.join("payload/."), DOWNLOADS)?;
        }
        Ok(())
    }

    pub(super) fn start(&self, node: Node) -> Result<()> {
        docker(&["start", self.daemon(node)?])?;
        wait(Duration::from_secs(30), || {
            Ok(self
                .rpc(node, "session_get", &serde_json::json!({}))
                .is_ok())
        })
    }

    pub(super) fn rpc(&self, node: Node, method: &str, args: &Value) -> Result<Value> {
        let cmd = if node.reference() {
            "--legacy-rpc"
        } else {
            "--rpc"
        };
        let ep = format!("{}:9091", node.ip(self.subnet));
        let arg = args.to_string();
        let val = docker(&[
            "exec",
            &self.fixture,
            WORKER,
            "swarm",
            cmd,
            &ep,
            method,
            &arg,
        ])?;
        serde_json::from_slice(&val).map_err(|e| io::Error::other(e).into())
    }

    pub(super) fn http(&self, port: u16, path: &str) -> Result<Value> {
        let ep = format!("{}:{port}", fixture(self.subnet));
        let val = docker(&["exec", &self.fixture, WORKER, "swarm", "--http", &ep, path])?;
        serde_json::from_slice(&val).map_err(|e| io::Error::other(e).into())
    }

    pub(super) fn push(&self, node: Node, local: &Path, remote: &str) -> Result<()> {
        let id = self.daemon(node)?;
        let up = as_text(docker(&["inspect", "-f", "{{.State.Running}}", id])?)?;
        if local.is_file() && up == "true" {
            let mut cmd = Command::new("docker");
            cmd.args(["exec", "-i", id, "sh", "-c"]);
            cmd.args(["rm -f \"$1\" && cat > \"$1\"", "_", remote]);
            cmd.stdin(fs::File::open(local)?);
            checked("docker exec", cmd.output()?)?;
            return Ok(());
        }
        copy(local, format!("{id}:{remote}"))
    }

    pub(super) fn pull(&self, node: Node, remote: &str, local: &Path) -> Result<()> {
        copy(format!("{}:{remote}", self.daemon(node)?), local)
    }

    pub(super) fn exec(&self, node: Node, args: &[&str]) -> Result<Vec<u8>> {
        let mut command = Command::new("docker");
        command.args(["exec", self.daemon(node)?]).args(args);
        checked("docker exec", command.output()?)
    }

    fn daemon(&self, node: Node) -> Result<&str> {
        self.daemons
            .iter()
            .find(|(candidate, _)| *candidate == node)
            .map(|(_, id)| id.as_str())
            .ok_or_else(|| fail("daemon is not part of this scenario"))
    }

    pub(super) fn stop(&self, node: Node) -> Result<()> {
        let id = self.daemon(node)?;
        let limit = if node.reference() { "20" } else { "8" };
        let start = Instant::now();
        docker(&["stop", "--time", limit, id])?;
        ensure(
            node.reference() || start.elapsed() <= STOP,
            format!("{} exceeded its eight-second stop bound", node.service()),
        )?;
        ensure(
            as_text(docker(&["inspect", "--format", "{{.State.ExitCode}}", id])?)? == "0",
            format!("{} did not stop cleanly", node.service()),
        )
    }

    pub(super) fn stop_all(&self) -> Result<()> {
        for &(node, _) in &self.daemons {
            self.stop(node)?;
        }
        Ok(())
    }

    pub(super) fn finish(mut self) -> Result<()> {
        checked("compose down", self.down()?)?;
        self.finished = true;
        Ok(())
    }
}

impl Drop for Swarm {
    fn drop(&mut self) {
        if !self.finished {
            let _ = self.down();
        }
    }
}

pub(super) fn wait(timeout: Duration, mut ready: impl FnMut() -> Result<bool>) -> Result<()> {
    let started = Instant::now();
    loop {
        if ready()? {
            return Ok(());
        }
        ensure(started.elapsed() < timeout, "swarm condition timed out")?;
        thread::sleep(Duration::from_millis(50));
    }
}

fn copy(source: impl AsRef<OsStr>, destination: impl AsRef<OsStr>) -> Result<()> {
    let mut cmd = Command::new("docker");
    cmd.arg("cp").arg(source).arg(destination);
    checked("docker cp", cmd.output()?)?;
    Ok(())
}

fn docker(args: &[&str]) -> Result<Vec<u8>> {
    checked("docker", Command::new("docker").args(args).output()?)
}

fn checked(action: &str, output: Output) -> Result<Vec<u8>> {
    ensure(
        output.status.success(),
        format!("{action}: {}", String::from_utf8_lossy(&output.stderr)),
    )?;
    Ok(output.stdout)
}

fn as_text(output: Vec<u8>) -> Result<String> {
    Ok(String::from_utf8(output)
        .map_err(io::Error::other)?
        .trim()
        .to_owned())
}

fn subnet_string(subnet: u8) -> String { subnet.to_string() }

fn validate_worker(path: &Path, platform: &str) -> Result<()> {
    let machine = match platform {
        "linux/arm64" => 183u16,
        "linux/amd64" => 62,
        _ => {
            return Err(fail(
                "TR_SWARM_HELPER_PLATFORM must be linux/arm64 or linux/amd64",
            ));
        }
    };
    let mut header = [0; 20];
    fs::File::open(path)?.read_exact(&mut header)?;
    ensure(
        header.starts_with(b"\x7fELF\x02\x01")
            && header.get(18..20) == Some(machine.to_le_bytes().as_slice()),
        "TR_HARNESS_LINUX must point to a Linux ELF tr-harness for the selected helper platform",
    )}
