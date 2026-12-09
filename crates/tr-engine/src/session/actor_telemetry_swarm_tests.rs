//! End-to-end Tier 2 swarm telemetry & D-46 `prune_utp_orphans` upload cleanup tests.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use bytes::Bytes;
use tr_codec::PeerId;
use tr_codec::bitfield::Bitfield;

use super::*;
use crate::net::FamilyPolicy;
use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
use crate::peer::io::PeerTransport;
use crate::peer::utp::{UtpConnectionId, UtpStream, command_channel};
use crate::peer::wire::piece_io::REQUEST_TIMEOUT;
use crate::peer::wire::{UPLOAD_CREDIT_LIMIT, WireEvent, WireOptions};
use crate::peer::{BlockRequest, PeerAddr, PeerConnectionId, PeerDirection, TransportKind};
use crate::seams::ManualClock;
use crate::session::actor::actor_verify::post::memleak_tests::{attach_fext_seed_peer, make_actor};
use crate::session::on_peer::{PeerControl, WireInput};

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn req(piece: u32, offset: u32) -> BlockRequest {
    BlockRequest {
        piece,
        offset,
        length: 16_384,
    }
}

fn register_uploads(
    actor: &mut SessionActor,
    tid: TorrentId,
    peer: PeerConnectionId,
    pieces: std::ops::Range<u32>,
    now_ms: u64,
) -> Res {
    let opts = WireOptions::default();
    let st = &mut actor.inbox.state;
    let mut ctrl = PeerControl {
        manager: &mut actor.network.manager,
        bandwidth: &mut st.bandwidth,
        pool: &mut st.blocks,
    };
    let entry = st.torrents.torrents.get_mut(&tid).ok_or("torrent")?;
    for piece in pieces {
        let input = WireInput {
            entry: &mut *entry,
            storage: None,
            blocklist: &st.blocklist,
            torrent_dir: &st.dirs.torrents,
            now_unix: 10,
        };
        let _ = actor.network.book.apply_wire(
            &mut ctrl,
            peer,
            WireEvent::Request(req(piece, 0)),
            input,
            opts,
            now_ms,
        )?;
    }
    Ok(())
}

pub(super) async fn attach_utp_peer(
    actor: &mut SessionActor,
    tid: TorrentId,
    ip_last: u8,
) -> Result<PeerConnectionId, Box<dyn std::error::Error>> {
    let hash = actor
        .inbox
        .state
        .torrents
        .torrents
        .get(&tid)
        .ok_or("torrent")?
        .torrent
        .info_hash;
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, 1, 0, ip_last)), 51413);
    let peer = PeerAddr::new(addr)?;
    let (cmd_tx, _cmd_rx) = command_channel();
    let cid = UtpConnectionId(u64::from(ip_last) + 500);
    let (stream, _feed) = UtpStream::channel(cid, cmd_tx);
    let tp = PeerTransport::utp(stream, peer, FamilyPolicy::V4Only)?;
    let hs = HandshakeOutcome {
        torrent: HandshakeTorrent {
            torrent: tid,
            info_hash: hash,
            peer_id: PeerId([1; 20]),
            private: false,
        },
        peer,
        peer_id: PeerId([ip_last; 20]),
        flags: Default::default(),
        transport: TransportKind::Utp,
        direction: PeerDirection::Inbound,
        crypto: HandshakeCrypto::Plaintext,
        buffered: Bytes::new(),
    };
    let st = &mut actor.inbox.state;
    let mut ctrl = PeerControl {
        manager: &mut actor.network.manager,
        bandwidth: &mut st.bandwidth,
        pool: &mut st.blocks,
    };
    let entry = st.torrents.torrents.get(&tid).ok_or("torrent")?;
    let tasks = (&mut actor.network.tasks, actor.network.peer_tx.clone());
    let pid = actor
        .network
        .book
        .attach(&mut ctrl, entry, hs, tp, &st.blocklist, tasks)?;
    actor.network.book.stamp_connected(pid, 1);
    actor.network.peers_by_id.insert(pid, tid);
    actor.network.utp_ids.insert(pid, cid);
    Ok(pid)
}

#[tokio::test(flavor = "current_thread")]
async fn upload_queue_peak_credit_cap_blocks_served_unchoked_and_orphan_cleanup() -> Res {
    let clock = ManualClock::new(200_000);
    let (mut actor, tmp) = make_actor(&clock, "tel-sw-up")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let (tid, p1, _srv) = attach_fext_seed_peer(&mut actor, dl).await?;
    let p2 = attach_utp_peer(&mut actor, tid, 20).await?;
    let opts = WireOptions::default();

    // 1. unchoked_peers_now live gauge: starts 0, unchoke 2 -> 2, choke 1 -> 1.
    actor.drain_subsystems();
    assert_eq!(actor.telemetry.swarm.unchoked_peers_now, 0);
    {
        let st = &mut actor.inbox.state;
        let mut ctrl = PeerControl {
            manager: &mut actor.network.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        actor.network.book.set_choke(&mut ctrl, p1, false, opts, 1);
        actor.network.book.set_choke(&mut ctrl, p2, false, opts, 1);
    }
    actor.drain_subsystems();
    assert_eq!(actor.telemetry.swarm.unchoked_peers_now, 2);
    {
        let st = &mut actor.inbox.state;
        let mut ctrl = PeerControl {
            manager: &mut actor.network.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        actor.network.book.set_choke(&mut ctrl, p2, true, opts, 2);
    }
    actor.drain_subsystems();
    assert_eq!(actor.telemetry.swarm.unchoked_peers_now, 1);

    // 2. upload_queue_depth_now / peak + D-46 prune_utp_orphans clears peer uploads.
    actor.work.push_upload_back((p1, tid, req(0, 0)));
    actor.work.push_upload_back((p1, tid, req(1, 0)));
    actor.work.push_upload_back((p2, tid, req(2, 0)));
    actor.work.push_upload_front((p2, tid, req(3, 0)));
    *actor.work.upload_inflight.entry(p2).or_default() += 16_397;
    actor.drain_subsystems();
    assert_eq!(
        (
            actor.telemetry.swarm.upload_queue_depth_now,
            actor.telemetry.swarm.upload_queue_depth_peak
        ),
        (4, 4)
    );
    // Simulate p2 leaving PeerBook (e.g. flush closed it), then prune_utp_orphans cleans uploads.
    {
        let st = &mut actor.inbox.state;
        let mut ctrl = PeerControl {
            manager: &mut actor.network.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        actor.network.book.disconnect(&mut ctrl, p2);
    }
    actor.prune_utp_orphans();
    assert_eq!(actor.work.peer_upload_queued(p2), 0);
    assert!(!actor.work.upload_inflight.contains_key(&p2));
    actor.drain_subsystems();
    assert_eq!(
        (
            actor.telemetry.swarm.upload_queue_depth_now,
            actor.telemetry.swarm.upload_queue_depth_peak
        ),
        (2, 4)
    );

    // 3. upload_blocks_served: register 2 upload requests on p1, serve them via finish_upload.
    register_uploads(&mut actor, tid, p1, 0..2, 3)?;
    actor.work.clear_peer_upload_queue(p1);
    actor.finish_upload(p1, req(0, 0), Ok(Bytes::from(vec![0u8; 16_384])));
    actor.finish_upload(p1, req(1, 0), Ok(Bytes::from(vec![0u8; 16_384])));
    // Untracked request must NOT increment upload_blocks_served.
    actor.finish_upload(p1, req(2, 0), Ok(Bytes::from(vec![0u8; 16_384])));
    actor.drain_subsystems();
    assert_eq!(actor.telemetry.swarm.upload_blocks_served, 2);

    // 4. upload_credit_capped: avail < 14 AND 14 <= avail < frame_len each bump once per pump.
    actor
        .work
        .upload_inflight
        .insert(PeerConnectionId(999), UPLOAD_CREDIT_LIMIT);
    actor.work.push_upload_back((p1, tid, req(0, 0)));
    actor.pump_uploads();
    actor.drain_subsystems();
    assert_eq!(actor.telemetry.swarm.upload_credit_capped, 1);
    actor.work.clear_peer_upload_queue(p1);
    register_uploads(&mut actor, tid, p1, 0..3, 4)?;
    for piece in 0..3u32 {
        actor.work.push_upload_back((p1, tid, req(piece, 0)));
    }
    actor
        .work
        .upload_inflight
        .insert(PeerConnectionId(999), UPLOAD_CREDIT_LIMIT - 100);
    actor.pump_uploads();
    actor.drain_subsystems();
    assert_eq!(actor.telemetry.swarm.upload_credit_capped, 2);
    assert_eq!(actor.work.upload_queue.len(), 3);

    actor.disconnect(p1);
    actor.drain_subsystems();
    assert_eq!(actor.telemetry.swarm.unchoked_peers_now, 0);
    tokio::join!(
        actor.work.tasks.shutdown(),
        actor.network.sockets.shutdown(),
        actor.network.tasks.shutdown()
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn block_request_pipeline_tracks_sent_cancelled_timed_out_and_snubs() -> Res {
    let clock = ManualClock::new(200_000);
    let (mut actor, tmp) = make_actor(&clock, "tel-sw-req")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let (tid, p1, _srv) = attach_fext_seed_peer(&mut actor, dl).await?;
    let opts = WireOptions::default();
    let t0 = actor.now_utp();

    // Send 4 block requests (pieces 0, 1, 2, 3) -> block_requests_sent == 4.
    {
        let st = &mut actor.inbox.state;
        let mut ctrl = PeerControl {
            manager: &mut actor.network.manager,
            bandwidth: &mut st.bandwidth,
            pool: &mut st.blocks,
        };
        let reqs = [req(0, 0), req(1, 0), req(2, 0), req(3, 0)];
        assert!(
            actor
                .network
                .book
                .request_downloads(&mut ctrl, p1, &reqs, opts, t0)?
        );
        // Cancel piece 0 via endgame/webseed cancel_download_block -> block_requests_cancelled == 1.
        actor
            .network
            .book
            .cancel_download_block(&mut ctrl, tid, 0, opts, t0 + 1)?;
        // Cancel piece 1 via DND sync_dnd -> block_requests_cancelled == 2.
        let mut wanted = Bitfield::new(4);
        wanted.set(0, true);
        wanted.set(2, true);
        wanted.set(3, true);
        let have = Bitfield::new(4);
        actor
            .network
            .book
            .sync_dnd(&mut ctrl, tid, (&wanted, &have), opts, t0 + 2);
        // Expire remaining 2 requests (pieces 2 & 3) past REQUEST_TIMEOUT -> timed_out == 2, peer_snubs == 1.
        let after = t0 + REQUEST_TIMEOUT.as_millis() as u64 + 1;
        let idle = actor.network.book.tick(&mut ctrl, opts, after);
        assert!(idle.is_empty());
    }

    let json = actor.telemetry_json(&RpcTelemetrySnapshot::default());
    let sw = &actor.telemetry.swarm;
    assert_eq!(sw.block_requests_sent, 4);
    assert_eq!(sw.block_requests_cancelled, 2);
    assert_eq!(sw.block_requests_timed_out, 2);
    assert_eq!(sw.peer_snubs, 1);
    assert!(json.contains("\"block_requests_sent\":4"));
    assert!(json.contains("\"block_requests_cancelled\":2"));
    assert!(json.contains("\"block_requests_timed_out\":2"));
    assert!(json.contains("\"peer_snubs\":1"));

    actor.disconnect(p1);
    tokio::join!(
        actor.work.tasks.shutdown(),
        actor.network.sockets.shutdown(),
        actor.network.tasks.shutdown()
    );
    Ok(())
}
