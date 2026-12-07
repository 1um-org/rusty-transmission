//! Docker command and helper binary validation utilities.
use super::matrix::Node;
use super::runtime::Swarm;
use super::{Result, ensure, fail};
use crate::HarnessError;
use serde_json::{Value, json};
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

pub(super) const WORKER: &str = "/tmp/tr-harness";

const DIAG_FIELDS: [&str; 12] = [
    "status",
    "error",
    "error_string",
    "have_valid",
    "have_unchecked",
    "left_until_done",
    "total_size",
    "corrupt_ever",
    "peers_connected",
    "rate_download",
    "rate_upload",
    "peers",
];

pub(super) fn transfer_timeout_diag(
    swarm: &Swarm<'_, '_>,
    nodes: &[Node],
    hash: &str,
    err: HarnessError,
) -> HarnessError {
    let mut out = format!("{err}\n--- transfer timeout diag ---");
    let params = json!({"ids": [hash], "fields": DIAG_FIELDS});
    for &node in nodes {
        let svc = node.service();
        match swarm.rpc(node, "torrent_get", &params) {
            Ok(reply) => {
                let row = reply.pointer("/torrents/0").unwrap_or(&Value::Null);
                let _ = write!(out, "\n  {svc}: {}", format_node_row(row));
            }
            Err(rpc_err) => {
                let _ = write!(out, "\n  {svc}: rpc_err={rpc_err}");
            }
        }
        if !node.reference() {
            let _ = write!(out, "\n  {svc} logs: {}", container_logs_tail(swarm, node));
        }
    }
    fail(out)
}

fn format_node_row(row: &Value) -> String {
    let u = |k: &str| row.get(k).and_then(Value::as_u64).unwrap_or(0);
    let i = |k: &str| row.get(k).and_then(Value::as_i64).unwrap_or(-1);
    let s = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or("");
    let peers = row
        .get("peers")
        .and_then(Value::as_array)
        .map(|list| list.iter().map(format_peer).collect::<Vec<_>>().join("; "))
        .unwrap_or_default();
    format!(
        "st={} err={}({:?}) valid={} unchk={} left={} tot={} corr={} pc={} rd={} ru={} peers=[{peers}]",
        i("status"),
        i("error"),
        s("error_string"),
        u("have_valid"),
        u("have_unchecked"),
        u("left_until_done"),
        u("total_size"),
        u("corrupt_ever"),
        u("peers_connected"),
        u("rate_download"),
        u("rate_upload"),
    )
}

fn format_peer(peer: &Value) -> String {
    let s = |k: &str| peer.get(k).and_then(Value::as_str).unwrap_or("");
    let b = |k: &str| u8::from(peer.get(k).and_then(Value::as_bool).unwrap_or(false));
    let u = |k: &str| peer.get(k).and_then(Value::as_u64).unwrap_or(0);
    format!(
        "{}({},{},cc={},ci={},pc={},pi={},rtc={},rtp={},btc={},btp={})",
        s("address"),
        s("client_name"),
        s("flag_str"),
        b("client_is_choked"),
        b("client_is_interested"),
        b("peer_is_choked"),
        b("peer_is_interested"),
        u("rate_to_client"),
        u("rate_to_peer"),
        u("bytes_to_client"),
        u("bytes_to_peer"),
    )
}

fn container_logs_tail(swarm: &Swarm<'_, '_>, node: Node) -> String {
    let Ok(id) = swarm.daemon(node) else {
        return "<missing container>".into();
    };
    let Ok(output) = Command::new("docker")
        .args(["logs", "--tail", "40", id])
        .output()
    else {
        return "<docker logs failed>".into();
    };
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.is_empty() {
        if !text.is_empty() && !text.ends_with('\n') {
            text.push('\n');
        }
        text.push_str(&stderr);
    }
    let trimmed = text.trim();
    if trimmed.is_empty() {
        "<empty>".into()
    } else {
        trimmed.replace('\n', " | ")
    }
}

pub(super) fn copy(source: impl AsRef<OsStr>, destination: impl AsRef<OsStr>) -> Result<()> {
    let mut cmd = Command::new("docker");
    cmd.arg("cp").arg(source).arg(destination);
    checked("docker cp", cmd.output()?)?;
    Ok(())
}

pub(super) fn docker(args: &[&str]) -> Result<Vec<u8>> {
    checked("docker", Command::new("docker").args(args).output()?)
}

pub(super) fn checked(action: &str, output: Output) -> Result<Vec<u8>> {
    ensure(
        output.status.success(),
        format!("{action}: {}", String::from_utf8_lossy(&output.stderr)),
    )?;
    Ok(output.stdout)
}

pub(super) fn as_text(output: Vec<u8>) -> Result<String> {
    Ok(String::from_utf8(output)
        .map_err(io::Error::other)?
        .trim()
        .to_owned())
}

pub(super) fn subnet_string(subnet: u8) -> String {
    subnet.to_string()
}

pub(super) fn product_platform() -> Result<String> {
    if let Ok(p) = std::env::var("TR_SWARM_PRODUCT_PLATFORM") {
        let p = p.trim();
        if !p.is_empty() {
            ensure(
                matches!(p, "linux/amd64" | "linux/arm64"),
                format!("unsupported TR_SWARM_PRODUCT_PLATFORM `{p}`"),
            )?;
            let _ = io::Write::write_fmt(
                &mut io::stderr().lock(),
                format_args!("swarm: using TR_SWARM_PRODUCT_PLATFORM={p}\n"),
            );
            return Ok(p.to_owned());
        }
    }
    let img = std::env::var("TR_IMAGE")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| "rusty-transmission/transmission:latest".into());
    let args = ["image", "inspect", "-f", "{{.Os}}/{{.Architecture}}", &img];
    let platform = as_text(docker(&args)?)?;
    ensure(
        matches!(platform.as_str(), "linux/amd64" | "linux/arm64"),
        format!("unsupported Docker platform `{platform}` for image `{img}`"),
    )?;
    Ok(platform)
}

pub(super) fn validate_worker(path: &Path, platform: &str) -> Result<()> {
    ensure(
        matches!(platform, "linux/arm64" | "linux/amd64"),
        "TR_SWARM_HELPER_PLATFORM must be linux/arm64 or linux/amd64",
    )?;
    crate::docker_util::validate_linux_elf(path, Some(platform))?;
    Ok(())
}
