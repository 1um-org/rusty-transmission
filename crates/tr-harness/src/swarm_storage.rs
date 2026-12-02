//! Storage, queue, watchdir and tick-aligned bandwidth scenarios.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::matrix::{Case, Kind, Node, Round, Trace};
use super::runtime::{DOWNLOADS, Swarm, wait};
use super::transfer::{entry, verify_files};
use super::{Data, FIXTURE, Result, ensure, fail};

pub(super) fn stage_fixture(work: &Path, case: Case, round: Round) -> Result<()> {
    if case.kind == Kind::Blocklist {
        fs::write(
            work.join("payload/blocklist.txt"),
            b"test-fixture:192.0.2.10-192.0.2.20\n",
        )?;
    }
    let mut routes = serde_json::Map::new();
    match round.trace {
        Trace::FaultedUdp => fs::write(
            work.join("tracker-faults"),
            br#"{"seed":7,"drop_per_mille":35,"reorder_per_mille":200,"reorder_delay_ms":25,"jitter_ms":12}"#,
        )?,
        Trace::Encryption { .. } | Trace::Transport { .. } => {
            let seed_dials = matches!(round.trace, Trace::Encryption { seed_dials: true, .. });
            let (dials, accepts) = if seed_dials {
                (round.seeders, round.leechers)
            } else {
                (round.leechers, round.seeders)
            };
            for node in dials {
                routes.insert(
                    node.ip().into(),
                    json!(accepts.iter().map(|node| node.ip()).collect::<Vec<_>>()),
                );
            }
        }
        _ if case.kind == Kind::Pex => {
            if let [bridge, leaf] = round.leechers {
                routes.insert(
                    bridge.ip().into(),
                    json!(round.seeders.iter().map(|node| node.ip()).collect::<Vec<_>>()),
                );
                routes.insert(leaf.ip().into(), json!([bridge.ip()]));
            }
        }
        _ => {}
    }
    if !routes.is_empty() {
        fs::write(
            work.join("tracker-routes.json"),
            serde_json::to_vec(&routes).map_err(std::io::Error::other)?,
        )?;
    }
    Ok(())
}

pub(super) fn configure(kind: Kind, trace: Trace, settings: &mut Value) {
    if matches!(kind, Kind::Queue | Kind::QueueVerify) {
        set(
            settings,
            json!({"download_queue_enabled":true,"download_queue_size":1}),
        );
    }
    if kind == Kind::Blocklist {
        set(
            settings,
            json!({"blocklist_enabled":true,"blocklist_url":format!("http://{FIXTURE}:8080/seed/blocklist.txt")}),
        );
    }
    if matches!(trace, Trace::Webseed(true)) {
        set(
            settings,
            json!({"speed_limit_up_enabled":true,"speed_limit_up":2000}),
        );
    }
}

fn set(settings: &mut Value, extras: Value) {
    if let (Some(settings), Value::Object(extras)) = (settings.as_object_mut(), extras) {
        settings.extend(extras);
    }
}

pub(super) fn before_start(
    swarm: &Swarm,
    node: Node,
    data: &Data,
    kind: Kind,
    trace: Trace,
) -> Result<()> {
    if kind == Kind::Blocklist {
        let reply = swarm.rpc(node, "blocklist_update", &json!({}))?;
        ensure(
            reply.get("blocklist_size").and_then(Value::as_u64) == Some(1),
            format!("unexpected blocklist: {reply}"),
        )?;
    }
    if let Trace::Limit(limit) = trace
        && kind == Kind::SpeedDown
    {
        super::rates::configure_limit(swarm, node, data, limit, "down", "download")?;
    }
    Ok(())
}

pub(super) fn apply_started(swarm: &Swarm, node: Node, trace: Trace, seed: bool) -> Result<()> {
    if let Trace::Transport { seeder, leecher } = trace {
        let pref = if seed { seeder } else { leecher };
        swarm.rpc(node, "session_set", &json!({"preferred_transports": pref}))?;
    } else if let Trace::Webseed(with_peer) = trace
        && !seed
    {
        swarm.http(
            8080,
            if with_peer {
                "/_admin/set?rate=150000"
            } else {
                "/_admin/set?rate=0"
            },
        )?;
    }
    Ok(())
}

pub(super) fn watch_add(swarm: &Swarm, node: Node, data: &Data) -> Result<()> {
    swarm.push(node, &data.torrent, "/tmp/watch.torrent")?;
    swarm.exec(node, &["cp", "/tmp/watch.torrent", "/watch/.incoming"])?;
    swarm.exec(node, &["mv", "/watch/.incoming", "/watch/fixture.torrent"])?;
    let status = || -> Result<Option<u64>> {
        Ok(entry(swarm, node, data, &["status"])?
            .get("status")
            .and_then(Value::as_u64))
    };
    wait(Duration::from_secs(45), || {
        Ok(status()?.is_some_and(|v| v != 1 && v != 2))
    })?;
    action(swarm, node, data, "torrent_stop")?;
    wait(Duration::from_secs(15), || Ok(status()? == Some(0)))?;
    action(swarm, node, data, "torrent_start")?;
    wait(Duration::from_secs(15), || {
        Ok(status()?.is_some_and(|v| v != 0))
    })
}

pub(super) fn after_transfer(
    swarm: &Swarm,
    node: Node,
    work: &Path,
    data: &Data,
    kind: Kind,
) -> Result<()> {
    match kind {
        Kind::Move => {
            swarm.exec(node, &["mkdir", "-p", "/downloads/moved"])?;
            swarm.rpc(
                node,
                "torrent_set_location",
                &json!({"ids":[data.hash],"location":"/downloads/moved","move":true}),
            )?;
            verify_files(swarm, node, work, "/downloads/moved", data)?;
            swarm.exec(
                node,
                &["test", "!", "-e", &format!("{DOWNLOADS}/{}", data.root)],
            )?;
        }
        Kind::Rename => {
            let (path, digest) = data
                .files
                .first()
                .ok_or_else(|| fail("rename fixture missing"))?;
            swarm.rpc(
                node,
                "torrent_rename_path",
                &json!({"ids":[data.hash],"path":path,"name":"renamed.bin"}),
            )?;
            let renamed = Path::new(path).with_file_name("renamed.bin");
            let target = work.join("renamed");
            swarm.pull(node, &format!("{DOWNLOADS}/{}", renamed.display()), &target)?;
            ensure(
                tr_codec::crypto::sha256_digest(&fs::read(target)?) == *digest,
                "renamed data changed",
            )?;
            swarm.exec(node, &["test", "!", "-e", &format!("{DOWNLOADS}/{path}")])?;
        }
        Kind::Verify => {
            action(swarm, node, data, "torrent_verify")?;
            wait(Duration::from_secs(45), || {
                let row = entry(swarm, node, data, &["status", "have_valid", "corrupt_ever"])?;
                Ok(row
                    .get("status")
                    .and_then(Value::as_u64)
                    .is_some_and(|value| value != 1 && value != 2)
                    && row.get("have_valid") == Some(&json!(data.size))
                    && row.get("corrupt_ever") == Some(&json!(0)))
            })?;
        }
        Kind::Remove => {
            let keep = json!({"ids":[data.hash],"delete_local_data":false});
            swarm.rpc(node, "torrent_remove", &keep)?;
            ensure(
                entry(swarm, node, data, &["name"])?.is_null(),
                "remove retained torrent",
            )?;
            verify_files(swarm, node, work, DOWNLOADS, data)?;
            let add = json!({"filename":"/tmp/fixture.torrent","paused":true});
            swarm.rpc(node, "torrent_add", &add)?;
            let purge = json!({"ids":[data.hash],"delete_local_data":true});
            swarm.rpc(node, "torrent_remove", &purge)?;
            swarm.exec(
                node,
                &["test", "!", "-e", &format!("{DOWNLOADS}/{}", data.root)],
            )?;
        }
        Kind::Queue | Kind::QueueVerify => queue(swarm, node, work, data, kind)?,
        _ => {}
    }
    Ok(())
}

fn action(swarm: &Swarm, node: Node, data: &Data, method: &str) -> Result<()> {
    swarm.rpc(node, method, &json!({"ids":[data.hash]}))?;
    Ok(())
}

fn queue(swarm: &Swarm, node: Node, work: &Path, data: &Data, kind: Kind) -> Result<()> {
    let first = Data::create(
        work,
        "queued-first",
        kind,
        Trace::Payload(super::matrix::Payload::Tiny),
        40,
    )?;
    let second = Data::create(
        work,
        "queued-second",
        kind,
        Trace::Payload(super::matrix::Payload::Tiny),
        41,
    )?;
    for item in [&first, &second] {
        let source = format!("/tmp/{}.torrent", item.root);
        swarm.push(node, &item.torrent, &source)?;
        swarm.rpc(
            node,
            "torrent_add",
            &json!({"filename":source,"paused":true}),
        )?;
    }
    let status = |item| -> Result<u64> {
        Ok(entry(swarm, node, item, &["status"])?
            .get("status")
            .and_then(Value::as_u64)
            .unwrap_or(u64::MAX))
    };
    wait(Duration::from_secs(45), || {
        Ok(status(&first)? == 0 && status(&second)? == 0)
    })?;
    action(swarm, node, &first, "torrent_start")?;
    action(swarm, node, &second, "torrent_start")?;
    wait(Duration::from_secs(10), || {
        Ok(status(&first)? == 4 && status(&second)? == 3)
    })?;
    action(swarm, node, &second, "queue_move_top")?;
    let positions = |item| -> Result<Value> {
        Ok(entry(swarm, node, item, &["queue_position"])?
            .get("queue_position")
            .cloned()
            .unwrap_or(Value::Null))
    };
    ensure(
        positions(&second)?
            .as_u64()
            .zip(positions(&first)?.as_u64())
            .is_some_and(|(second, first)| second < first),
        "queue_move_top did not change transfer order",
    )?;
    if kind == Kind::QueueVerify {
        action(swarm, node, &second, "torrent_verify")?;
    }
    action(swarm, node, &first, "torrent_stop")?;
    wait(Duration::from_secs(20), || {
        Ok(status(&second)? == 4 && status(&first)? == 0)
    })?;
    for item in [&first, &second] {
        swarm.rpc(
            node,
            "torrent_remove",
            &json!({"ids":[item.hash],"delete_local_data":true}),
        )?;
    }
    action(swarm, node, data, "torrent_stop")
}
