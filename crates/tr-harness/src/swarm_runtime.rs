//! Scope Docker operations to a uniquely named internal Compose project.
use super::matrix::Node;
use super::runtime_util::{WORKER, as_text, checked, copy, docker, subnet_string, validate_worker};
use super::{Data, Result, ensure, fail, fixture};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use std::{fs, io};
use tr_codec::compat::{Style, convert_outgoing};
pub(super) const DOWNLOADS: &str = "/downloads/complete";
const STOP: Duration = Duration::from_secs(8);

pub(super) fn product_platform() -> String {
    if let Ok(p) = std::env::var("TR_SWARM_PRODUCT_PLATFORM")
        && !p.trim().is_empty()
    {
        return p;
    }
    let img = std::env::var("TR_IMAGE")
        .unwrap_or_else(|_| "rusty-transmission/transmission:latest".into());
    let args = ["image", "inspect", "-f", "{{.Os}}/{{.Architecture}}", &img];
    docker(&args)
        .and_then(as_text)
        .ok()
        .filter(|p| matches!(p.as_str(), "linux/amd64" | "linux/arm64"))
        .unwrap_or_else(|| "linux/amd64".into())
}

pub(super) struct Swarm<'scope, 'env: 'scope> {
    teardown_scope: &'scope std::thread::Scope<'scope, 'env>,
    name: String,
    compose_file: PathBuf,
    platform: String,
    product_platform: String,
    work: PathBuf,
    fixture: String,
    pub(super) subnet: u8,
    daemons: Vec<(Node, String)>,
    finished: bool,
    teardown: super::teardown::SenderTicket,
}
impl<'scope, 'env: 'scope> Swarm<'scope, 'env> {
    pub(super) fn setup(
        name: &str,
        work: &Path,
        nodes: impl IntoIterator<Item = Node>,
        (subnet, webseed, product_platform): (u8, bool, &str),
        teardown_scope: &'scope std::thread::Scope<'scope, 'env>,
        teardown: super::teardown::SenderTicket,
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
            teardown_scope,
            name: name.to_owned(),
            compose_file,
            platform,
            product_platform: product_platform.to_owned(),
            work: work.to_owned(),
            fixture: String::new(),
            subnet,
            daemons: Vec::new(),
            finished: false,
            teardown,
        };
        let mut unique = Vec::new();
        for node in nodes {
            if !unique.contains(&node) {
                unique.push(node);
            }
        }
        let services: Vec<_> = std::iter::once("fixture")
            .chain(unique.iter().map(|n| n.service()))
            .collect();
        let mut up = swarm.compose();
        up.args(["up", "--no-start", "--pull", "never"])
            .args(&services);
        checked("compose up", up.output()?)?;
        let mut ids = swarm.ids()?;
        let mut take = |svc: &str| {
            ids.remove(svc)
                .ok_or_else(|| fail(format!("missing Compose service {svc}")))
        };
        swarm.fixture = take("fixture")?;
        copy(&worker, format!("{}:{WORKER}", swarm.fixture))?;
        let fdir = work.join("fixture");
        copy(&fdir, format!("{}:/tmp/swarm", swarm.fixture))?;
        if webseed {
            let pdir = work.join("payload");
            copy(&pdir, format!("{}:/tmp/swarm/payload", swarm.fixture))?;
        }
        swarm.daemons = unique
            .into_iter()
            .map(|n| Ok((n, take(n.service())?)))
            .collect::<Result<_>>()?;
        docker(&["start", &swarm.fixture])?;
        Ok(swarm)
    }
    fn compose(&self) -> Command {
        let mut cmd = Command::new("docker");
        cmd.args(["compose", "-f"]).arg(&self.compose_file);
        cmd.args(["-p", &self.name])
            .env("TR_SWARM_HELPER_PLATFORM", &self.platform)
            .env("TR_SWARM_PRODUCT_PLATFORM", &self.product_platform)
            .env("TR_SWARM_SUBNET", subnet_string(self.subnet));
        cmd
    }

    fn ids(&self) -> Result<BTreeMap<String, String>> {
        let mut cmd = self.compose();
        cmd.args(["ps", "--all", "--format", "{{.Service}} {{.ID}}"]);
        let text = as_text(checked("compose ps", cmd.output()?)?)?;
        Ok(text
            .lines()
            .filter_map(|line| {
                let mut p = line.split_whitespace();
                Some((p.next()?.to_owned(), p.next()?.to_owned()))
            })
            .collect())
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
        self.copy_stopped(node, &config, "/config/settings.json")?;
        if let Some(source) = bootstrap {
            let path = self.work.join(format!("bootstrap-{}", node.service()));
            fs::write(&path, source)?;
            self.copy_stopped(node, &path, "/config/dht.bootstrap")?;
        }
        if data.is_some() {
            self.copy_stopped(node, &self.work.join("payload/."), DOWNLOADS)?;
        }
        Ok(())
    }

    fn copy_stopped(&self, node: Node, local: &Path, remote: &str) -> Result<()> {
        copy(local, format!("{}:{remote}", self.daemon(node)?))
    }

    pub(super) fn start(&self, node: Node) -> Result<()> {
        docker(&["start", self.daemon(node)?])?;
        wait(Duration::from_secs(30), || {
            Ok(self
                .rpc(node, "session_get", &serde_json::json!({}))
                .is_ok())
        })
        .map_err(|err| fail(format!("start {}: {err}", node.service())))
    }

    /// Upstream 4.1.4 writes group limits as floats (`700.0`) that its own loader drops to `0`.
    pub(super) fn normalize_reference_groups(&self, node: Node) -> Result<()> {
        if !node.reference() {
            return Ok(());
        }
        let path = self.work.join(format!("{}-groups.json", node.service()));
        self.pull(node, "/config/bandwidth-groups.json", &path)?;
        let groups = tr_codec::json::state_files::parse_bandwidth_groups(&fs::read(&path)?)
            .map_err(io::Error::other)?;
        let encoded = tr_codec::json::state_files::encode_bandwidth_groups(&groups)
            .map_err(io::Error::other)?;
        fs::write(&path, encoded)?;
        self.push(node, &path, "/config/bandwidth-groups.json")
    }

    pub(super) fn rpc(&self, node: Node, method: &str, args: &Value) -> Result<Value> {
        let mode = if node.reference() {
            "--legacy-rpc"
        } else {
            "--rpc"
        };
        let (ep, arg) = (format!("{}:9091", node.ip(self.subnet)), args.to_string());
        let mut cmd = Command::new("docker");
        cmd.args(["exec", &self.fixture, WORKER, "swarm"]);
        cmd.args([mode, &ep, method, &arg]);
        serde_json::from_slice(&checked("docker", cmd.output()?)?)
            .map_err(|e| io::Error::other(e).into())
    }

    pub(super) fn rpc_nodes(
        &self,
        nodes: &[Node],
        method: &str,
        params: &Value,
    ) -> Result<Vec<Value>> {
        super::batch::rpc_nodes(&self.fixture, self.subnet, nodes, method, params)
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

    pub(super) fn daemon(&self, node: Node) -> Result<&str> {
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

    pub(super) fn finish(mut self) -> Result<()> {
        self.begin_teardown();
        Ok(())
    }

    fn begin_teardown(&mut self) {
        if self.finished {
            return;
        }
        self.finished = true;
        super::teardown::schedule(
            self.teardown_scope,
            self.name.clone(),
            self.compose_file.clone(),
            self.platform.clone(),
            self.subnet,
            self.teardown.clone(),
        );
    }
}

impl<'scope, 'env: 'scope> Drop for Swarm<'scope, 'env> {
    fn drop(&mut self) {
        self.begin_teardown();
    }
}

pub(super) fn wait(timeout: Duration, ready: impl FnMut() -> Result<bool>) -> Result<()> {
    let tick = Duration::from_millis(50);
    crate::docker_util::wait_for(timeout, tick, "swarm condition timed out", ready)
}
