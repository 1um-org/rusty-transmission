//! RPC operations shared by transfer, storage and verification scenarios.
use super::matrix::{Kind, Node, Trace};
use super::runtime::{DOWNLOADS, Swarm};
use super::{Data, Result, ensure, fail, fixture};
use serde_json::{Value, json};

pub(super) fn entry(
    swarm: &Swarm<'_, '_>,
    node: Node,
    data: &Data,
    fields: &[&str],
) -> Result<Value> {
    let reply = swarm.rpc(
        node,
        "torrent_get",
        &json!({"ids":[data.hash], "fields":fields}),
    )?;
    Ok(reply.pointer("/torrents/0").cloned().unwrap_or(Value::Null))
}

pub(super) fn checked(
    swarm: &Swarm<'_, '_>,
    node: Node,
    data: &Data,
    size: Option<u64>,
) -> Result<bool> {
    let row = entry(swarm, node, data, &["status", "have_valid"])?;
    Ok(row.get("status").and_then(Value::as_u64) == Some(0)
        && size.is_none_or(|size| row.get("have_valid").and_then(Value::as_u64) == Some(size)))
}

pub(super) fn add(
    swarm: &Swarm<'_, '_>,
    node: Node,
    data: &Data,
    magnet: bool,
    paused: bool,
) -> Result<()> {
    let source = if magnet {
        format!(
            "magnet:?xt=urn:btih:{}&tr=http%3A%2F%2F{}%3A6969%2Fannounce",
            data.hash,
            fixture(swarm.subnet)
        )
    } else {
        swarm.push(node, &data.torrent, "/tmp/fixture.torrent")?;
        "/tmp/fixture.torrent".into()
    };
    let reply = swarm.rpc(
        node,
        "torrent_add",
        &json!({"filename":source, "paused":paused,
        "download_dir":DOWNLOADS, "labels":["swarm"]}),
    )?;
    ensure(
        reply
            .pointer("/torrent_added/hash_string")
            .or_else(|| reply.pointer("/torrent_duplicate/hash_string"))
            .and_then(Value::as_str)
            == Some(data.hash.as_str()),
        format!("unexpected torrent_add response: {reply}"),
    )
}

pub(super) fn start(swarm: &Swarm<'_, '_>, node: Node, data: &Data) -> Result<()> {
    swarm.rpc(node, "torrent_start", &json!({"ids":[data.hash]}))?;
    Ok(())
}

pub(super) fn baseline(kind: Kind, trace: Trace, seed: bool) -> Value {
    let (transports, encryption) = match trace {
        Trace::Transport { .. } => (&["tcp"][..], "preferred"),
        Trace::Encryption {
            seeder, leecher, ..
        } => (&["tcp"][..], if seed { seeder } else { leecher }),
        _ if kind == Kind::Utp => (&["utp"][..], "allowed"),
        _ => (&["tcp"][..], "allowed"),
    };
    json!({
        "download_dir": DOWNLOADS, "incomplete_dir_enabled":false, "rename_partial_files":true,
        "watch_dir":"/watch", "watch_dir_enabled":kind == Kind::Watch, "peer_port":51413,
        "rpc_bind_address":"0.0.0.0", "rpc_whitelist_enabled":false,
        "rpc_host_whitelist_enabled":false, "rpc_authentication_required":false,
        "rpc_enabled":true, "preferred_transports":transports, "utp_enabled":transports.contains(&"utp"),
        "dht_enabled":matches!(kind,Kind::Dht | Kind::DhtDaemons), "lpd_enabled":kind == Kind::Lpd,
        "pex_enabled":kind == Kind::Pex, "port_forwarding_enabled":false, "encryption":encryption,
        "speed_limit_up_enabled":seed && matches!(kind,Kind::Limit | Kind::Light | Kind::Pex), "speed_limit_up":if kind == Kind::Pex { 400 } else { 4000 },
    })
}
