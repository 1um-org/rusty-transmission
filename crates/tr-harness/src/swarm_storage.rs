//! Storage, queue, watchdir and tick-aligned bandwidth scenarios.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::matrix::{Case, Kind, Node, Round, Trace};
use super::runtime::{DOWNLOADS, Swarm, wait};
use super::transfer::{entry, verify_files};
use super::{Data, Result, ensure, fail, fixture};

pub(super) fn stage_fixture(work: &Path, case: Case, round: Round, subnet: u8) -> Result<()> {
    let dir = work.join("fixture");
    fs::create_dir_all(&dir)?;
    if case.kind == Kind::Blocklist {
        fs::create_dir_all(dir.join("payload"))?;
        let block = format!(
            "block-r2:{}-{}\n",
            Node::Product1.ip(subnet),
            Node::Reference2.ip(subnet)
        );
        fs::write(dir.join("payload/blocklist-r2.txt"), block)?;
        fs::write(
            dir.join("payload/blocklist.txt"),
            b"test-fixture:192.0.2.10-192.0.2.20\n",
        )?;
    }
    let mut routes = serde_json::Map::new();
    match round.trace {
        Trace::FaultedUdp => fs::write(
            dir.join("tracker-faults"),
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
                    node.ip(subnet),
                    json!(accepts.iter().map(|node| node.ip(subnet)).collect::<Vec<_>>()),
                );
            }
        }
        _ if case.kind == Kind::Pex => {
            if let [bridge, leaf] = round.leechers {
                routes.insert(
                    bridge.ip(subnet),
                    json!(round.seeders.iter().map(|node| node.ip(subnet)).collect::<Vec<_>>()),
                );
                routes.insert(leaf.ip(subnet), json!([bridge.ip(subnet)]));
            }
        }
        _ => {}
    }
    if !routes.is_empty() {
        fs::write(
            dir.join("tracker-routes.json"),
            serde_json::to_vec(&routes).map_err(std::io::Error::other)?,
        )?;
    }
    Ok(())
}

pub(super) fn configure(kind: Kind, trace: Trace, settings: &mut Value, subnet: u8) {
    if matches!(kind, Kind::Queue | Kind::QueueVerify) {
        set(
            settings,
            json!({"download_queue_enabled":true,"download_queue_size":1}),
        );
    }
    if kind == Kind::Blocklist {
        let url = format!("http://{}:8080/seed/blocklist-r2.txt", fixture(subnet));
        set(
            settings,
            json!({"blocklist_enabled":true,"blocklist_url":url}),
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
    swarm: &Swarm<'_, '_>,
    node: Node,
    data: &Data,
    kind: Kind,
    trace: Trace,
) -> Result<()> {
    if kind == Kind::Blocklist {
        blocklist_negative_control(swarm, node, data)?;
    }
    if let Trace::Limit(limit) = trace
        && kind == Kind::SpeedDown
    {
        super::rates::configure_limit(swarm, node, data, limit, "down", "download")?;
    }
    Ok(())
}

fn blocklist_negative_control(swarm: &Swarm<'_, '_>, node: Node, data: &Data) -> Result<()> {
    let load = || -> Result<()> {
        let reply = swarm.rpc(node, "blocklist_update", &json!({}))?;
        ensure(
            reply.get("blocklist_size").and_then(Value::as_u64) == Some(1),
            format!("unexpected blocklist: {reply}"),
        )
    };
    load()?;
    action(swarm, node, data, "torrent_start")?;
    let until = std::time::Instant::now() + Duration::from_secs(4);
    while std::time::Instant::now() < until {
        let fields = ["peers_connected", "have_valid", "corrupt_ever"];
        let row = entry(swarm, node, data, &fields)?;
        ensure(
            row.get("peers_connected") == Some(&json!(0))
                && row.get("have_valid") == Some(&json!(0))
                && row.get("corrupt_ever") == Some(&json!(0)),
            format!("blocklist failed to block R2 on {}: {row}", node.service()),
        )?;
        std::thread::sleep(Duration::from_millis(500));
    }
    action(swarm, node, data, "torrent_stop")?;
    // Wait for upstream async stop completion before subsequent torrent_start.
    wait(Duration::from_secs(15), || {
        Ok(entry(swarm, node, data, &["status"])?.get("status") == Some(&json!(0)))
    })?;
    let url = format!("http://{}:8080/seed/blocklist.txt", fixture(swarm.subnet));
    swarm.rpc(node, "session_set", &json!({"blocklist_url": url}))?;
    load()
}

pub(super) fn apply_started(
    swarm: &Swarm<'_, '_>,
    node: Node,
    trace: Trace,
    seed: bool,
) -> Result<()> {
    if let Trace::Transport { seeder, leecher } = trace {
        let pref = if seed { seeder } else { leecher };
        swarm.rpc(node, "session_set", &json!({"preferred_transports": pref}))?;
    } else if let Trace::Webseed(with_peer) = trace
        && !seed
    {
        let path = if with_peer {
            "/_admin/set?rate=150000"
        } else {
            "/_admin/set?rate=0"
        };
        swarm.http(8080, path)?;
    }
    Ok(())
}

pub(super) fn watch_add(swarm: &Swarm<'_, '_>, node: Node, data: &Data) -> Result<()> {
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
    // The watched .torrent is unpaused: it must start and finish on its own.
    wait(Duration::from_secs(150), || {
        let row = entry(swarm, node, data, &["status", "have_valid"])?;
        Ok(row.get("have_valid") == Some(&json!(data.size))
            && row.get("status").and_then(Value::as_u64) != Some(0))
    })
}

pub(super) fn after_transfer(
    swarm: &Swarm<'_, '_>,
    node: Node,
    work: &Path,
    data: &Data,
    kind: Kind,
) -> Result<()> {
    match kind {
        Kind::Move => {
            swarm.exec(node, &["mkdir", "-p", "/downloads/moved"])?;
            let args = json!({"ids":[data.hash],"location":"/downloads/moved","move":true});
            swarm.rpc(node, "torrent_set_location", &args)?;
            verify_files(swarm, node, work, "/downloads/moved", data)?;
            let gone = format!("{DOWNLOADS}/{}", data.root);
            swarm.exec(node, &["test", "!", "-e", &gone])?;
        }
        Kind::Rename => {
            let (path, digest) = data.files.first().ok_or_else(|| fail("rename missing"))?;
            let args = json!({"ids":[data.hash],"path":path,"name":"renamed.bin"});
            swarm.rpc(node, "torrent_rename_path", &args)?;
            let renamed = Path::new(path).with_file_name("renamed.bin");
            let target = work.join("renamed");
            swarm.pull(node, &format!("{DOWNLOADS}/{}", renamed.display()), &target)?;
            ensure(
                tr_codec::crypto::sha256_digest(&fs::read(target)?) == *digest,
                "renamed data changed",
            )?;
            swarm.exec(node, &["test", "!", "-e", &format!("{DOWNLOADS}/{path}")])?;
        }
        Kind::Verify => super::storage_verify::verify_corrupt(swarm, node, work, data)?,
        Kind::Remove => {
            let keep = json!({"ids":[data.hash],"delete_local_data":false});
            swarm.rpc(node, "torrent_remove", &keep)?;
            ensure(
                entry(swarm, node, data, &["name"])?.is_null(),
                "remove kept",
            )?;
            verify_files(swarm, node, work, DOWNLOADS, data)?;
            let add = json!({"filename":"/tmp/fixture.torrent","paused":true});
            swarm.rpc(node, "torrent_add", &add)?;
            let purge = json!({"ids":[data.hash],"delete_local_data":true});
            swarm.rpc(node, "torrent_remove", &purge)?;
            let gone = format!("{DOWNLOADS}/{}", data.root);
            swarm.exec(node, &["test", "!", "-e", &gone])?;
        }
        Kind::Queue | Kind::QueueVerify => queue(swarm, node, work, data, kind)?,
        _ => {}
    }
    Ok(())
}

pub(super) fn action(swarm: &Swarm<'_, '_>, node: Node, data: &Data, method: &str) -> Result<()> {
    swarm.rpc(node, method, &json!({"ids":[data.hash]}))?;
    Ok(())
}

fn queue(swarm: &Swarm<'_, '_>, node: Node, work: &Path, data: &Data, kind: Kind) -> Result<()> {
    let tiny = Trace::Payload(super::matrix::Payload::Tiny);
    let first = Data::create(work, "queued-first", kind, tiny, 40, swarm.subnet, None)?;
    let second = Data::create(work, "queued-second", kind, tiny, 41, swarm.subnet, None)?;
    for item in [&first, &second] {
        let source = format!("/tmp/{}.torrent", item.root);
        swarm.push(node, &item.torrent, &source)?;
        let add = json!({"filename":source,"paused":true});
        swarm.rpc(node, "torrent_add", &add)?;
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
        let rm = json!({"ids":[item.hash],"delete_local_data":true});
        swarm.rpc(node, "torrent_remove", &rm)?;
    }
    action(swarm, node, data, "torrent_stop")
}
