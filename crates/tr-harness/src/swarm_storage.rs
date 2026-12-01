//! Storage, queue, watchdir and tick-aligned bandwidth scenarios.

use std::fs;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use super::matrix::{Kind, Node, Trace};
use super::runtime::{DOWNLOADS, Swarm, wait};
use super::transfer::{entry, verify_files};
use super::{Data, FIXTURE, Result, ensure, fail};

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

pub(super) fn watch_add(swarm: &Swarm, node: Node, data: &Data) -> Result<()> {
    swarm.push(node, &data.torrent, "/tmp/watch.torrent")?;
    swarm.exec(node, &["cp", "/tmp/watch.torrent", "/watch/.incoming"])?;
    swarm.exec(node, &["mv", "/watch/.incoming", "/watch/fixture.torrent"])?;
    wait(Duration::from_secs(45), || {
        let row = entry(swarm, node, data, &["status"])?;
        Ok(row
            .get("status")
            .and_then(Value::as_u64)
            .is_some_and(|value| value != 1 && value != 2))
    })?;
    action(swarm, node, data, "torrent_stop")?;
    action(swarm, node, data, "torrent_start")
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
            swarm.rpc(
                node,
                "torrent_remove",
                &json!({"ids":[data.hash],"delete_local_data":false}),
            )?;
            ensure(
                entry(swarm, node, data, &["name"])?.is_null(),
                "remove retained torrent",
            )?;
            verify_files(swarm, node, work, DOWNLOADS, data)?;
            swarm.rpc(
                node,
                "torrent_add",
                &json!({"filename":"/tmp/fixture.torrent","paused":true}),
            )?;
            swarm.rpc(
                node,
                "torrent_remove",
                &json!({"ids":[data.hash],"delete_local_data":true}),
            )?;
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
