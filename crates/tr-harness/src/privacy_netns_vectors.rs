use serde_json::json;

use crate::HarnessError;
use crate::privacy_netns::docker::{Result, docker, product_image, rpc};
use crate::privacy_netns::{
    DIRECT, MAGNET, Netns, PREFLIGHT, RPC, add_tracker, check, fetch, progress, remove_daemon, v4,
    v6,
};

pub(super) fn check_slot0(net: &mut Netns) -> Result<()> {
    strict_v1_v5(net)?;
    progress("slot 0 ok: strict_v1_v5 (V1..V5)");
    private_torrent(net)?;
    progress("slot 0 ok: private_torrent (V4)");
    os_policy(net)?;
    progress("slot 0 ok: os_policy (V5, V8)");
    hooks(net)?;
    progress("slot 0 ok: hooks (V8)");
    Ok(())
}

fn strict_v1_v5(net: &mut Netns) -> Result<()> {
    let strict = net.daemon(true, "", "", false, true)?;
    let slot = net.slot;
    let traffic = net.observe(&strict, PREFLIGHT, |worker| {
        add_tracker(worker, DIRECT)?;
        let locked = rpc(worker, RPC, "session_set", json!({
            "lpd_enabled":false,"dht_enabled":false,"blocklist_url":"http://fixture.test:8080/payload"
        }))?;
        check(4, locked.get("error").is_some(), "discovery settings were writable")?;
        let port = rpc(worker, RPC, "port_test", json!({}))?;
        check(5, port.get("error").is_some(), "strict port_test was accepted")?;
        fetch(worker, &format!("http://{}:8080/payload", v4(slot, 1, 10)))
    })?;
    for vector in 1..=5 {
        check(
            vector,
            !traffic.leak(vector),
            format!("strict traffic: {traffic:?}"),
        )?;
    }
    remove_daemon(&strict)
}

fn private_torrent(net: &mut Netns) -> Result<()> {
    use crate::privacy_netns::docker::result;
    use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};

    let address = format!("http://{}:8080/announce", v4(net.slot, 1, 10));
    let mut tracker = AnnounceList::new();
    tracker.add(&address, 0);
    let bytes = makemeta(&MakemetaInput {
        name: "private.bin",
        files: &[("private.bin", 4)],
        piece_size: 16384,
        piece_hashes: &[tr_codec::crypto::sha1_digest(b"test")],
        announce_list: Some(&tracker),
        is_private: true,
        ..MakemetaInput::default()
    })
    .map_err(std::io::Error::other)?;
    let meta = parse_torrent(&bytes).map_err(std::io::Error::other)?;
    let hash = meta
        .info_hash
        .ok_or_else(|| crate::privacy_netns::docker::fail("missing private v1 hash"))?
        .to_string();
    let path = net.fixture.temporary("private.torrent");
    std::fs::write(&path, bytes)?;
    let id = net.daemon(true, &v4(net.slot, 1, 20), "", true, true)?;
    net.fixture
        .copy(&path, &format!("{id}:/downloads/complete/private.torrent"))?;
    let traffic = net.observe_hash(&id, PREFLIGHT, Some(&hash), |worker| {
        result(rpc(worker, RPC, "session_set", json!({"peer_port":51414}))?)?;
        let args = json!({"filename":"/downloads/complete/private.torrent","paused":false});
        result(rpc(worker, RPC, "torrent_add", args)?)?;
        Ok(())
    })?;
    check(
        4,
        traffic.dht > 0 && traffic.private_dht == 0,
        "private torrent DHT privacy or scoped DHT control failed",
    )?;
    remove_daemon(&id)
}

pub(super) fn dns_policy(net: &mut Netns) -> Result<()> {
    let direct = net.daemon(true, "", "", true, false)?;
    let slot = net.slot;
    let traffic = net.observe(&direct, PREFLIGHT, |worker| {
        fetch(worker, "http://v6.fixture.test:8080/payload")?;
        fetch(
            worker,
            &format!("http://[{}]:8080/payload", v6(slot, 1, 10)),
        )?;
        fetch(worker, &format!("http://{}:8080/payload", v4(slot, 1, 10)))
    })?;
    check(
        5,
        traffic.http > 0,
        "allow-private-fetch did not reach the isolated fixture",
    )?;
    check(6, traffic.ipv6 == 0, "V4Only emitted IPv6")?;
    remove_daemon(&direct)?;
    for proxy in ["socks5h", "http"] {
        let addr = format!("{proxy}://{}:1080", v4(net.slot, 1, 10));
        let id = net.daemon(true, "", &addr, true, false)?;
        let traffic = net.observe(&id, PREFLIGHT, |w| {
            fetch(w, "http://fixture.test:8080/payload")
        })?;
        check(
            6,
            traffic.proxy > 0 && !traffic.leak(6),
            format!("proxied traffic: {traffic:?}"),
        )?;
        remove_daemon(&id)?;
    }
    progress("slot 1 ok: dns_policy (V5, V6)");
    Ok(())
}

pub(super) fn rebind(net: &mut Netns) -> Result<()> {
    for strict in [false, true] {
        let vpn = v4(net.slot, 1, 20);
        let id = net.daemon(strict, if strict { &vpn } else { "" }, "", true, false)?;
        docker(&["network", "disconnect", &net.vpn, &id])?;
        let seconds = if strict { 35 } else { PREFLIGHT };
        let slot = net.slot;
        let traffic = net.observe(&id, seconds, |worker| {
            add_tracker(worker, &format!("http://{}:8080/announce", v4(slot, 2, 10)))?;
            if strict {
                let url = format!("http://{}:8080/payload", v4(slot, 2, 10));
                let reply = rpc(worker, RPC, "torrent_add", json!({"filename": url}))?;
                let d = reply.to_string().to_ascii_lowercase();
                let lost = d.contains("address not available")
                    || d.contains("cannot assign requested address")
                    || d.contains("bind failed");
                check(
                    7,
                    lost,
                    "bound HTTP fetch did not report the lost source address",
                )?;
            }
            Ok(())
        })?;
        let ok = if strict {
            !traffic.leak(7)
        } else {
            traffic.physical != 0 && traffic.http != 0
        };
        check(
            7,
            ok,
            format!("route-loss traffic strict={strict}: {traffic:?}"),
        )?;
        let map_e = |e: crate::HarnessError| HarnessError::Privacy {
            vector: 7,
            detail: e.to_string(),
        };
        remove_daemon(&id).map_err(map_e)?;
    }
    progress("slot 2 ok: rebind (V7)");
    Ok(())
}

fn os_policy(net: &mut Netns) -> Result<()> {
    let id = net.daemon(true, "", "", false, true)?;
    let value = docker(&["exec", &id, "stat", "-c", "%a", "/config/settings.json"])?;
    check(8, value == "600", "settings.json is not private")?;
    let owner = docker(&["exec", &id, "stat", "-c", "%u", "/proc/1/fd"])?;
    check(
        8,
        owner == "0",
        "procfs does not reflect a non-dumpable daemon",
    )?;
    docker(&[
        "exec",
        &id,
        "ln",
        "-s",
        "/config/settings.json",
        "/downloads/complete/escape.torrent",
    ])?;
    let original = "/downloads/complete/original.torrent";
    let priv_t = net.fixture.temporary("private.torrent");
    net.fixture
        .copy(&priv_t, &format!("{id}:/downloads/complete/link-source"))?;
    docker(&[
        "exec",
        &id,
        "cp",
        "/downloads/complete/link-source",
        original,
    ])?;
    docker(&[
        "exec",
        &id,
        "ln",
        original,
        "/downloads/complete/twin.torrent",
    ])?;
    let traffic = net.observe(&id, 3, |worker| {
        for params in [
            json!({"filename":"/config/settings.json"}),
            json!({"filename":"/downloads/complete/escape.torrent"}),
            json!({"filename":"/downloads/complete/twin.torrent"}),
            json!({"filename":MAGNET, "download_dir":"/config"}),
        ] {
            let reply = rpc(worker, RPC, "torrent_add", params)?;
            check(
                8,
                reply.get("error").is_some(),
                "an RPC path escaped immutable storage roots",
            )?;
        }
        let reply = rpc(
            worker,
            RPC,
            "session_set",
            json!({"download_dir":"/config","incomplete_dir":"/config"}),
        )?;
        check(
            8,
            reply.get("error").is_some(),
            "session settings escaped storage roots",
        )
    })?;
    check(
        8,
        !traffic.leak(8),
        format!("storage test emitted unexpected traffic: {traffic:?}"),
    )?;
    remove_daemon(&id)?;
    for scheme in ["socks4", "socks4a", "socks5"] {
        let proxy = format!(
            "TR_SETTING_PROXY_URL={scheme}://{}:1080",
            v4(net.slot, 1, 10)
        );
        crate::privacy_netns::docker::reject_environment(&mut net.fixture, &proxy).map_err(
            |error| HarnessError::Privacy {
                vector: 5,
                detail: error.to_string(),
            },
        )?;
    }
    Ok(())
}

fn hooks(net: &mut Netns) -> Result<()> {
    use crate::privacy_netns::docker::{PRODUCT_SANDBOX, raw, ready, result, wait_for};
    use std::os::unix::fs::PermissionsExt as _;
    use std::time::Duration;

    let script = net.fixture.temporary("fixture-hook.sh");
    std::fs::write(&script, b"#!/bin/sh\nenv > /downloads/complete/hook.env\n")?;
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))?;
    let env = [
        "TR_PRIVACY_PROFILE=vpn-strict",
        "TR_TORRENT_HOOK_ROOT=/downloads/complete",
        "TR_SETTING_RPC_BIND_ADDRESS=127.0.0.1",
        "LEAK_SENTINEL=fixture",
        "TR_SETTING_SCRIPT_TORRENT_ADDED_ENABLED=true",
        "TR_SETTING_SCRIPT_TORRENT_ADDED_FILENAME=/downloads/complete/fixture-hook.sh",
    ];
    let (plat, vpn_ip) = (
        net.fixture.product_platform().to_owned(),
        v4(net.slot, 1, 20),
    );
    let mut flags = vec!["--network", &net.vpn, "--ip", &vpn_ip, "--platform", &plat];
    flags.extend_from_slice(PRODUCT_SANDBOX);
    flags.extend(env.into_iter().flat_map(|v| ["--env", v]));
    let id = net
        .fixture
        .create(&flags, &product_image(), &["--allow-scripts"])?;
    docker(&["start", &id])?;
    ready(&id, Duration::from_secs(15))?;
    let dst = format!("{id}:/downloads/complete/fixture-hook.sh");
    net.fixture.copy(&script, &dst)?;
    net.observe(&id, 10, |worker| {
        let args = json!({"filename":MAGNET,"paused":true});
        result(rpc(worker, RPC, "torrent_add", args)?)?;
        let path = "/downloads/complete/hook.env";
        wait_for(Duration::from_secs(5), || {
            Ok(raw(&["exec", &id, "test", "-s", path])?.status.success())
        })
        .map_err(|e| HarnessError::Privacy {
            vector: 8,
            detail: e.to_string(),
        })?;
        let env = docker(&["exec", &id, "cat", path])?;
        let ok = !env.contains("LEAK_SENTINEL=")
            && !env.contains("TR_TORRENT_HOOK_ROOT=")
            && env.contains("TR_TORRENT_HASH=");
        check(8, ok, "hook inherited daemon process settings")
    })?;
    remove_daemon(&id)
}
