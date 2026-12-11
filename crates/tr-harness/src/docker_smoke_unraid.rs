//! Unraid template shape: vpn-netns daemon joined to a sidecar netns with IPv6 disabled.

use std::io;

use serde_json::{Value, json};
use tr_codec::base64_encode;

use crate::privacy_netns::docker::{Fixture, HELPER, Result, docker, raw, result};

use super::{ensure, health, remove};

const FORWARDED_PORT: u16 = 51820;
const USER: &str = "unraid";
const PASS: &str = "fixture-pass";
const DISABLE_IPV6: [&str; 4] = [
    "--sysctl",
    "net.ipv6.conf.all.disable_ipv6=1",
    "--sysctl",
    "net.ipv6.conf.default.disable_ipv6=1",
];

/// Starts the daemon the way `unraid/rusty-transmission.xml` does, inside a stand-in sidecar
/// namespace with the sidecar template's IPv6 sysctls, and checks binds and the port file.
pub(super) fn ipv6_disabled_netns(
    fixture: &mut Fixture,
    image: &str,
    platform: &str,
) -> Result<()> {
    let mut sidecar_flags = vec!["--network", "none"];
    sidecar_flags.extend(DISABLE_IPV6);
    let sidecar = fixture.worker(&sidecar_flags, &["privacy-netns", "--stub-worker"])?;
    docker(&["start", &sidecar])?;
    let mounts = seed_volumes(fixture, image, platform)?;
    let namespace = format!("container:{sidecar}");
    let username = format!("TRANSMISSION_RPC_USERNAME={USER}");
    let password = format!("TRANSMISSION_RPC_PASSWORD={PASS}");
    let mut flags = vec![
        "--platform",
        platform,
        "--network",
        &namespace,
        "--user",
        "99:100",
    ];
    for mount in &mounts {
        flags.extend(["--mount", mount.as_str()]);
    }
    flags.extend(UNRAID_FLAGS);
    flags.extend([
        "--env",
        &username,
        "--env",
        &password,
        "--env",
        "TR_PEER_PORT_FILE=/run/vpn/forwarded_port",
    ]);
    let daemon = fixture.create(&flags, image, &[])?;
    docker(&["start", &daemon])?;
    health(&daemon)?;
    ensure(
        docker(&[
            "exec",
            &daemon,
            "cat",
            "/proc/sys/net/ipv6/conf/all/disable_ipv6",
        ])? == "1",
        "IPv6 is not disabled in the shared namespace",
    )?;
    let reply = rpc(&sidecar, json!({"fields": ["peer_port"]}))?;
    ensure(
        reply.get("peer_port") == Some(&json!(FORWARDED_PORT)),
        format!("peer port does not follow TR_PEER_PORT_FILE: {reply}"),
    )?;
    let listening = format!(":{FORWARDED_PORT:04X} 00000000:0000 0A");
    ensure(
        docker(&["exec", &daemon, "cat", "/proc/net/tcp"])?.contains(&listening),
        "no IPv4 peer listener on the forwarded port",
    )?;
    remove(&daemon)?;
    unwritable_volume_hint(fixture, image, platform, &namespace)
}

const UNRAID_FLAGS: [&str; 12] = [
    "--cap-drop=ALL",
    "--read-only",
    "--security-opt=no-new-privileges:true",
    "--tmpfs=/tmp",
    "--env",
    "TR_PRIVACY_PROFILE=vpn-netns",
    "--env",
    "TR_SETTING_DHT_ENABLED=true",
    "--env",
    "TR_SETTING_RPC_BIND_ADDRESS=0.0.0.0",
    "--env",
    "TZ=Etc/UTC",
];

/// Seeds `/config`, `/downloads`, `/watch` owned by 99:100 (as Unraid's Docker Safe New Perms
/// leaves them; `volume-nocopy` stops Docker re-copying image ownership into an empty volume,
/// as Unraid bind mounts never copy) and a read-only `/run/vpn` holding the sidecar's `"{port}\n"` file.
fn seed_volumes(fixture: &mut Fixture, image: &str, platform: &str) -> Result<Vec<String>> {
    let mut seed_flags = vec![
        "--platform".to_owned(),
        platform.to_owned(),
        "--network".to_owned(),
        "none".to_owned(),
        "--user".to_owned(),
        "0:0".to_owned(),
        "--entrypoint".to_owned(),
        "/bin/sh".to_owned(),
    ];
    let mut mounts = Vec::new();
    for (label, target, mode) in [
        ("cfg", "/config", ",volume-nocopy"),
        ("dl", "/downloads", ",volume-nocopy"),
        ("watch", "/watch", ",volume-nocopy"),
        ("run-vpn", "/run/vpn", ",readonly"),
    ] {
        let volume = fixture.volume(&format!("unraid-{label}"))?;
        seed_flags.extend([
            "--mount".to_owned(),
            format!("type=volume,source={volume},target={target}"),
        ]);
        mounts.push(format!("type=volume,source={volume},target={target}{mode}"));
    }
    let content = format!("{FORWARDED_PORT}\n");
    let flags: Vec<&str> = seed_flags.iter().map(String::as_str).collect();
    let script =
        "chown 99:100 /config /downloads /watch; printf '%s' \"$1\" > /run/vpn/forwarded_port";
    let seed = fixture.create(&flags, image, &["-ec", script, "seed", &content])?;
    docker(&["start", "-a", &seed])?;
    Ok(mounts)
}

fn rpc(worker: &str, params: Value) -> Result<Value> {
    let request = json!({"jsonrpc": "2.0", "id": 1, "method": "session_get", "params": params});
    let auth = format!(
        "Basic {}",
        base64_encode(format!("{USER}:{PASS}").as_bytes())
    );
    let body = request.to_string();
    let reply = docker(&[
        "exec",
        worker,
        HELPER,
        "privacy-netns",
        "--http-worker",
        "127.0.0.1:9091",
        "/transmission/rpc",
        &body,
        &auth,
    ])?;
    let reply: Value = serde_json::from_str(&reply).map_err(io::Error::other)?;
    let body = reply
        .get("body")
        .and_then(Value::as_str)
        .ok_or_else(|| io::Error::other(format!("RPC reply has no body: {reply}")))?;
    result(serde_json::from_str(body).map_err(io::Error::other)?)
}

/// `--user=99:100` on volumes owned by the image user must fail with the Unraid fix, not EACCES.
fn unwritable_volume_hint(
    fixture: &mut Fixture,
    image: &str,
    platform: &str,
    namespace: &str,
) -> Result<()> {
    let mut flags = vec![
        "--platform",
        platform,
        "--network",
        namespace,
        "--user",
        "99:100",
    ];
    flags.extend(UNRAID_FLAGS);
    let id = fixture.create(&flags, image, &[])?;
    docker(&["start", &id])?;
    let code = crate::privacy_netns::docker::exit_code(&id, std::time::Duration::from_secs(25))?;
    let logs = raw(&["logs", &id])?;
    let stderr = String::from_utf8_lossy(&logs.stderr);
    ensure(
        code == "1"
            && stderr.contains("not writable by uid 99 gid 100")
            && stderr.contains("Docker Safe New Perms"),
        format!("unwritable volume did not explain the fix: {stderr}"),
    )
}
