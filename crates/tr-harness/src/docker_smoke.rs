//! Container startup, RPC, persistence, and transfer acceptance checks.

use std::io;
use std::time::Duration;

use serde_json::{Value, json};

use crate::privacy_netns::docker::{Fixture, HELPER, Result, docker, fail, product_image, stop};

#[path = "docker_smoke_settings.rs"]
mod settings;
#[path = "docker_smoke_transfer.rs"]
mod transfer;
#[path = "docker_smoke_unraid.rs"]
mod unraid;

use settings::{credentials, pinned_settings, settings, start_errors};

const DAEMON_ADDR: &str = "10.201.1.20:9091";
pub fn run() -> Result<()> {
    let image = product_image();
    let arch = docker(&["image", "inspect", "-f", "{{.Architecture}}", &image])?;
    ensure(
        matches!(arch.as_str(), "amd64" | "arm64"),
        "unsupported product image architecture",
    )?;
    let platform = format!("linux/{arch}");
    if let Ok(expected) = std::env::var("PLATFORM") {
        ensure(
            platform == expected,
            "product image does not match PLATFORM",
        )?;
    }
    std::thread::scope(|scope| {
        let transfer = scope.spawn(|| {
            let mut fixture = Fixture::new(1)?;
            transfer::run(&mut fixture, &image, &platform)
        });
        let mut errors = Vec::new();
        if let Err(error) = smoke_primary(&image, &arch, &platform, &mut errors) {
            errors.push(error.to_string());
        }
        match transfer.join() {
            Ok(Ok(())) => {}
            Ok(Err(error)) => errors.push(format!("transfer: {error}")),
            Err(_) => errors.push("transfer: worker panicked".into()),
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(fail(errors.join("; ")))
        }
    })?;
    local_selftest()?;
    compose_policy()
}

fn smoke_primary(image: &str, arch: &str, platform: &str, errors: &mut Vec<String>) -> Result<()> {
    let mut fixture = Fixture::new(0)?;
    let network = fixture.network("smoke", "10.201.1.0/24", "fd00:201:1::/64")?;
    let worker = fixture.worker(
        &["--network", &network, "--ip", "10.201.1.10"],
        &["privacy-netns", "--stub-worker"],
    )?;
    docker(&["start", &worker])?;

    let cold = start(
        &mut fixture,
        image,
        platform,
        &network,
        "10.201.1.20",
        &[],
        &[],
    )?;
    ensure(
        docker(&["exec", &cold, "id", "-u"])? == "1000",
        "product does not run as UID 1000",
    )?;
    ensure(
        docker(&["exec", &cold, "id", "-g"])? == "1000",
        "product does not run as GID 1000",
    )?;
    crate::privacy_netns::docker::wait_for(Duration::from_secs(120), || {
        Ok(docker(&["inspect", "-f", "{{.State.Health.Status}}", &cold])? == "healthy")
    })?;
    let status = docker(&["exec", &cold, "cat", "/proc/1/status"])?;
    ensure(
        status.lines().any(|line| {
            line.strip_prefix("Uid:")
                .and_then(|uids| uids.split_whitespace().next())
                == Some("1000")
        }),
        "daemon PID 1 does not run as UID 1000",
    )?;
    ensure(
        docker(&["exec", &cold, "uname", "-m"])?
            == if arch == "amd64" { "x86_64" } else { "aarch64" },
        "container executable architecture mismatch",
    )?;
    sbom(image, &cold)?;
    docker(&["exec", &cold, "test", "-s", "/config/settings.json"])?;
    for root in ["/downloads/complete", "/downloads/incomplete", "/watch"] {
        docker(&["exec", &cold, "test", "-d", root])?;
    }
    let web = http(
        &worker,
        DAEMON_ADDR,
        "/transmission/web/%3Cscript%3E?x=1&y=2",
        None,
        None,
    )?;
    ensure(
        web.get("status") == Some(&json!(404))
            && web
                .get("body")
                .and_then(Value::as_str)
                .is_some_and(|body| body.contains("&amp;") && !body.contains("<script>")),
        "web omission or HTML escaping failed",
    )?;
    stop(&cold)?;
    docker(&["start", &cold])?;
    health(&cold)?;
    ensure(
        settings(&cold)?.get("download_dir").is_some(),
        "settings did not persist after restart",
    )?;
    remove(&cold)?;

    let unix = start(
        &mut fixture,
        image,
        platform,
        &network,
        "10.201.1.21",
        &["--env", "TR_SETTING_RPC_BIND_ADDRESS=unix:/config/rpc.sock"],
        &[],
    )?;
    ensure(
        docker(&["exec", &unix, "test", "-S", "/config/rpc.sock"]).is_ok()
            && docker(&["exec", &unix, "stat", "-c", "%a", "/config/rpc.sock"])? == "750",
        "Unix RPC socket mode mismatch",
    )?;
    docker(&["exec", &unix, "transmission-daemon", "--healthcheck"])?;
    remove(&unix)?;
    for (name, result) in [
        (
            "credentials",
            credentials(&mut fixture, image, platform, &network, &worker),
        ),
        ("start_errors", start_errors(&mut fixture, image, platform)),
        (
            "pinned_settings",
            pinned_settings(&mut fixture, image, platform, &network),
        ),
        (
            "unraid_ipv6_disabled",
            unraid::ipv6_disabled_netns(&mut fixture, image, platform),
        ),
    ] {
        if let Err(error) = result {
            errors.push(format!("{name}: {error}"));
        }
    }
    Ok(())
}

pub fn local_selftest() -> Result<()> {
    transfer::selftest()
}

pub(super) fn start(
    fixture: &mut Fixture,
    image: &str,
    platform: &str,
    network: &str,
    ip: &str,
    options: &[&str],
    daemon_options: &[&str],
) -> Result<String> {
    let mut flags = vec!["--platform", platform, "--network", network, "--ip", ip];
    flags.extend_from_slice(options);
    let id = fixture.create(&flags, image, daemon_options)?;
    docker(&["start", &id])?;
    health(&id)?;
    Ok(id)
}

pub(super) fn health(id: &str) -> Result<()> {
    crate::privacy_netns::docker::ready(id, Duration::from_secs(120))
}

fn sbom(image: &str, id: &str) -> Result<()> {
    let label = docker(&[
        "image",
        "inspect",
        "-f",
        "{{index .Config.Labels \"org.rusty-transmission.sbom-file\"}}",
        image,
    ])?;
    ensure(
        label == "/usr/share/doc/transmission/sbom.cdx.json",
        "missing SBOM image label",
    )?;
    let bytes = docker(&["exec", id, "cat", &label])?;
    let value: Value = serde_json::from_str(&bytes).map_err(io::Error::other)?;
    ensure(
        value.get("bomFormat") == Some(&json!("CycloneDX"))
            && value.get("specVersion") == Some(&json!("1.5")),
        "invalid CycloneDX SBOM",
    )?;
    let components = value
        .get("components")
        .and_then(Value::as_array)
        .ok_or_else(|| fail("SBOM has no components"))?;
    let references: std::collections::BTreeSet<_> = components
        .iter()
        .filter_map(|entry| entry.get("bom-ref").and_then(Value::as_str))
        .collect();
    ensure(
        references.len() == components.len(),
        "SBOM component refs missing or duplicate",
    )?;
    for required in ["transmission-daemon", "libc6"] {
        ensure(
            components.iter().any(|entry| {
                entry
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|name| {
                        name == required || name.starts_with(&format!("{required}:"))
                    })
            }),
            format!("SBOM has no {required} component"),
        )?;
    }
    docker(&[
        "exec",
        id,
        "test",
        "-s",
        "/usr/share/doc/transmission/PSL-LICENSE",
    ])?;
    Ok(())
}

pub(super) fn http(
    worker: &str,
    addr: &str,
    path: &str,
    body: Option<&str>,
    auth: Option<&str>,
) -> Result<Value> {
    let mut command = vec![
        "exec",
        worker,
        HELPER,
        "privacy-netns",
        "--http-worker",
        addr,
        path,
    ];
    command.extend(body);
    command.extend(auth);
    serde_json::from_str(&docker(&command)?).map_err(|error| io::Error::other(error).into())
}

fn compose_policy() -> Result<()> {
    let compose = include_str!("../../../docker/daemon/compose.vpn.yaml");
    for token in [
        "rusty-transmission/transmission:latest",
        "rusty-vpn-sidecar",
        "network_mode:",
        "cap_drop:",
        "- ALL",
        "read_only: true",
        "no-new-privileges:true",
    ] {
        ensure(
            compose.contains(token),
            format!("VPN composition missing {token}"),
        )?;
    }
    Ok(())
}

pub(super) fn ensure(condition: bool, detail: impl Into<String>) -> Result<()> {
    condition.then_some(()).ok_or_else(|| fail(detail.into()))
}

pub(super) fn remove(id: &str) -> Result<()> {
    stop(id)?;
    docker(&["rm", "-v", id]).map(|_| ())
}
