//! Strict-profile V1..V5 leak checks and private-torrent DHT isolation.

use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tr_codec::metainfo::{AnnounceList, MakemetaInput, makemeta, parse_torrent};

use crate::privacy_netns::docker::{Result, fail, result, rpc};
use crate::privacy_netns::{
    DIRECT, Netns, PREFLIGHT, RPC, add_tracker, check, fetch, remove_daemon, v4,
};

pub(super) fn assert_rpc_error(vector: u8, reply: &Value, expected: &str) -> Result<()> {
    let actual = reply
        .pointer("/error/data/error_string")
        .and_then(Value::as_str)
        .unwrap_or_default();
    check(
        vector,
        reply.get("error").is_some() && actual.contains(expected),
        format!("expected RPC error containing `{expected}`, got {reply}"),
    )
}

pub(super) fn strict_v1_v5(net: &mut Netns) -> Result<()> {
    let strict = net.daemon(true, "", "", false, true)?;
    let slot = net.slot;
    let traffic = net.observe(&strict, PREFLIGHT, |worker| {
        result(rpc(
            worker,
            RPC,
            "session_set",
            json!({"peer_port": 51414}),
        )?)?;
        add_tracker(worker, DIRECT)?;
        for (key, value) in [
            ("dht_enabled", json!(false)),
            ("lpd_enabled", json!(false)),
            ("port_forwarding_enabled", json!(false)),
            ("blocklist_url", json!("http://fixture.test:8080/payload")),
        ] {
            let reply = rpc(worker, RPC, "session_set", json!({ key: value }))?;
            assert_rpc_error(4, &reply, &format!("session setting {key} is locked"))?;
        }
        let port = rpc(worker, RPC, "port_test", json!({}))?;
        assert_rpc_error(5, &port, "port testing is disabled")?;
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

fn write_fixture_torrent(
    net: &Netns,
    filename: &str,
    payload: &[u8],
    tracker: &AnnounceList,
    is_private: bool,
) -> Result<(std::path::PathBuf, String)> {
    let bytes = makemeta(&MakemetaInput {
        name: filename,
        files: &[(filename, payload.len() as u64)],
        piece_size: 16_384,
        piece_hashes: &[tr_codec::crypto::sha1_digest(payload)],
        announce_list: Some(tracker),
        is_private,
        ..MakemetaInput::default()
    })
    .map_err(std::io::Error::other)?;
    let meta = parse_torrent(&bytes).map_err(std::io::Error::other)?;
    let hash = meta
        .info_hash
        .ok_or_else(|| fail(format!("missing v1 hash for {filename}")))?
        .to_string();
    let torrent_name = if is_private {
        "private.torrent"
    } else {
        "public.torrent"
    };
    let path = net.fixture.temporary(torrent_name);
    std::fs::write(&path, bytes)?;
    Ok((path, hash))
}

pub(super) fn private_torrent(net: &mut Netns) -> Result<()> {
    let address = format!("http://{}:8080/announce", v4(net.slot, 1, 10));
    let mut tracker = AnnounceList::new();
    tracker.add(&address, 0);
    let (priv_path, priv_hash) =
        write_fixture_torrent(net, "private.bin", b"test", &tracker, true)?;
    let (pub_path, _pub_hash) =
        write_fixture_torrent(net, "public.bin", b"public-companion", &tracker, false)?;
    let id = net.daemon(true, &v4(net.slot, 1, 20), "", true, true)?;
    let ready_at = Instant::now();
    net.fixture.copy(
        &priv_path,
        &format!("{id}:/downloads/complete/private.torrent"),
    )?;
    net.fixture.copy(
        &pub_path,
        &format!("{id}:/downloads/complete/public.torrent"),
    )?;
    // Ensure the daemon's initial 60s peer_info DHT announce sweep lands inside the 60s capture
    // window without rebinding peer_port (which would reset peer_info to now + 60s).
    if let Some(remaining) = Duration::from_secs(3).checked_sub(ready_at.elapsed()) {
        std::thread::sleep(remaining);
    }
    let traffic = net.observe_hash(&id, 60, Some(&priv_hash), |worker| {
        for path in [
            "/downloads/complete/private.torrent",
            "/downloads/complete/public.torrent",
        ] {
            let args = json!({"filename": path, "paused": false});
            result(rpc(worker, RPC, "torrent_add", args)?)?;
        }
        Ok(())
    })?;
    check(
        4,
        traffic.dht > 0 && traffic.public_dht > 0 && traffic.private_dht == 0,
        format!("private torrent DHT privacy or public DHT control failed: {traffic:?}"),
    )?;
    remove_daemon(&id)
}
