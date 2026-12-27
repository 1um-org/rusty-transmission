//! Unit tests for `PeerManager` transport, swarm, and seed-cooldown telemetry.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use super::*;
use crate::discovery::blocklist::Blocklist;
use crate::net::FamilyPolicy;
use crate::peer::PeerDirection;
use crate::peer::mgr::PeerManager;
use crate::stats::telemetry::{PreAdmissionRejectReason, RedialReason};
use crate::torrent::TorrentId;

type Res = Result<(), Box<dyn std::error::Error>>;

fn reason_count(t: &Telemetry, r: DisconnectReason) -> u64 {
    t.transport
        .peer_disconnects_by_reason
        .get(r.index())
        .copied()
        .unwrap_or(0)
}

fn reject_count(t: &Telemetry, r: PreAdmissionRejectReason) -> u64 {
    t.transport
        .pre_admission_rejects_by_reason
        .get(r.index())
        .copied()
        .unwrap_or(0)
}

fn sock(c: u8, d: u8) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::new(10, c, 0, d)), 6881)
}

#[test]
fn counters_accumulate_and_drain() {
    let mut d = PeerTelemetryDelta::default();
    let (inb, out) = (PeerDirection::Inbound, PeerDirection::Outbound);
    d.record_accept(TransportKind::Tcp, out, PeerSource::Tracker, 1);
    d.record_accept(TransportKind::Utp, out, PeerSource::Ltep, 2);
    d.record_accept(TransportKind::Utp, inb, PeerSource::Incoming, 3);
    d.note_redundant_seed_disconnect();
    d.note_limit_refusal();
    d.note_eviction();
    d.note_metadata_reset();
    d.note_retry_after_redundant_seed(false);
    for (tr, res) in [
        (TransportKind::Tcp, DialOutcome::Ok),
        (TransportKind::Tcp, DialOutcome::Err),
        (TransportKind::Tcp, DialOutcome::Timeout),
        (TransportKind::Utp, DialOutcome::Ok),
        (TransportKind::Utp, DialOutcome::Err),
        (TransportKind::Utp, DialOutcome::Timeout),
    ] {
        d.record_dial(tr, res);
    }
    for r in [
        DisconnectReason::IdleTimeout,
        DisconnectReason::RemoteEof,
        DisconnectReason::IoError,
        DisconnectReason::ProtocolError,
        DisconnectReason::ChokeOrLimit,
        DisconnectReason::Banned,
        DisconnectReason::Duplicate,
        DisconnectReason::StopOrShutdown,
    ] {
        d.record_disconnect(r);
    }
    for ms in [0, 5_000, 30_000, 300_000, 1_800_000, 7_200_000] {
        d.record_session_duration(ms);
    }
    for r in [
        RedialReason::Fresh,
        RedialReason::ShortSessionBackoff,
        RedialReason::DialRetry,
        RedialReason::RedundantSeedRetry,
    ] {
        d.record_redial(r);
    }
    for r in [
        PreAdmissionRejectReason::DuplicateIp,
        PreAdmissionRejectReason::PendingDialRace,
        PreAdmissionRejectReason::LimitRefusal,
        PreAdmissionRejectReason::BannedOrBlocked,
        PreAdmissionRejectReason::UnavailableTorrent,
    ] {
        d.record_pre_admission_reject(r);
    }
    d.note_block(100, true);
    d.note_block(50, false);
    d.note_uploaded(7);
    d.note_upload_credit_capped();
    d.note_upload_block_served();
    d.note_requests_sent(10);
    d.note_requests_cancelled(3);
    d.note_request_timeouts(4, 2);
    d.note_piece_hash(true, 16);
    d.note_piece_hash(false, 16);
    d.note_corrupt_source(CorruptSource::Webseed, 16);
    d.note_speed(9, 3);
    d.note_speed(4, 8);
    d.absorb_pieces(PieceCounts {
        dup_block_bytes: 11,
        dup_completed_block_bytes: 0,
        late_unrequested_block_bytes: 0,
        block_bytes: 5,
    });
    let mut t = Telemetry::default();
    d.drain_into(&mut t, 1, 1);
    let (x, s) = (&t.transport, &t.swarm);
    assert_eq!((x.accepts_tcp, x.accepts_utp), (1, 2));
    assert_eq!((x.accepts_inbound, x.accepts_outbound), (1, 2));
    assert_eq!(
        (x.dials_tcp_ok, x.dials_tcp_err, x.dials_tcp_timeout),
        (1, 1, 1)
    );
    assert_eq!(
        (x.dials_utp_ok, x.dials_utp_err, x.dials_utp_timeout),
        (1, 1, 1)
    );
    assert_eq!(
        (x.disconnects_redundant_seed, x.disconnects_limit_refusal),
        (1, 1)
    );
    assert_eq!(
        (x.disconnects_eviction, x.disconnects_metadata_reset),
        (1, 1)
    );
    assert_eq!(x.retries_after_redundant_seed, 1);
    assert_eq!(x.peer_disconnects_by_reason, [1; 8]);
    assert_eq!(x.peer_session_duration_ms_buckets, [1; 6]);
    assert_eq!(x.peer_redials_by_reason, [1; 4]);
    assert_eq!(x.pre_admission_rejects_by_reason, [1; 5]);
    assert_eq!(x.peers_by_source, [1, 0, 1, 0, 1, 0]);
    assert_eq!(
        (x.peers_now, x.peers_tcp_now, x.peers_utp_now, x.peers_peak),
        (2, 1, 1, 3)
    );
    assert_eq!((s.endgame_blocks, s.dup_block_bytes), (1, 11));
    assert_eq!(
        (s.piece_hash_ok, s.piece_hash_fail, s.corrupt_bytes),
        (1, 1, 16)
    );
    assert_eq!(s.corrupt_bytes_by_source, [0, 16, 0]);
    assert_eq!((s.downloaded_bytes, s.uploaded_bytes), (155, 7));
    assert_eq!((s.speed_down_peak_bps, s.speed_up_peak_bps), (9, 8));
    assert_eq!((s.upload_credit_capped, s.upload_blocks_served), (1, 1));
    assert_eq!(
        (
            s.block_requests_sent,
            s.block_requests_cancelled,
            s.block_requests_timed_out,
            s.peer_snubs
        ),
        (10, 3, 4, 2)
    );
    d.note_downloaded(45);
    d.note_blocklist_hit();
    d.drain_into(&mut t, 1, 1);
    assert_eq!((t.swarm.downloaded_bytes, t.swarm.endgame_blocks), (200, 1));
    assert_eq!(t.discovery.blocklist_hits, 1);
    d.drain_into(&mut t, 0, 0);
    assert_eq!(t.swarm.downloaded_bytes, 200);
    assert_eq!(
        (
            t.transport.peers_now,
            t.transport.peers_tcp_now,
            t.transport.peers_utp_now
        ),
        (0, 0, 0)
    );
}

#[test]
fn manager_accepts_transport_gauges_and_reject_reasons() -> Res {
    let (mut m, tor, bl) = (
        PeerManager::new(2, FamilyPolicy::default()),
        TorrentId(1),
        Blocklist::new(false),
    );
    let (tcp, utp, inb) = (
        TransportKind::Tcp,
        TransportKind::Utp,
        PeerDirection::Inbound,
    );
    m.register_torrent(tor, Some(2));
    m.set_torrent_state(tor, true, false);
    let c1 = m.accept_connection(tor, sock(0, 1), tcp, inb, &bl)?;
    let _c2 = m.accept_connection(tor, sock(0, 2), utp, inb, &bl)?;
    assert!(m.accept_connection(tor, sock(0, 3), tcp, inb, &bl).is_err());
    let mut t = Telemetry::default();
    m.drain_telemetry(&mut t);
    let x = &t.transport;
    assert_eq!(
        (
            x.accepts_tcp,
            x.accepts_utp,
            x.peers_now,
            x.peers_tcp_now,
            x.peers_utp_now,
            x.peers_peak
        ),
        (1, 1, 2, 1, 1, 2)
    );
    assert_eq!(x.peers_by_source, [2, 0, 0, 0, 0, 0]);
    assert_eq!(
        (
            x.accepts_inbound,
            x.accepts_outbound,
            x.disconnects_limit_refusal
        ),
        (2, 0, 1)
    );
    assert_eq!(reject_count(&t, PreAdmissionRejectReason::LimitRefusal), 1);
    assert_eq!(reason_count(&t, DisconnectReason::ChokeOrLimit), 0);
    assert_eq!(
        m.evict_unproductive_peer(tor, &[(c1.id, 40_000)], 30_000),
        Some(c1.id)
    );
    assert!(m.accept_connection(tor, sock(0, 2), tcp, inb, &bl).is_err());
    for _ in 0..crate::peer::mgr::counts::MAX_STRIKES {
        m.strike_peer(tor, sock(0, 4).ip())?;
    }
    assert!(m.accept_connection(tor, sock(0, 4), tcp, inb, &bl).is_err());
    assert!(
        m.accept_connection(TorrentId(99), sock(0, 5), tcp, inb, &bl)
            .is_err()
    );
    m.note_pre_admission_reject(PreAdmissionRejectReason::PendingDialRace);
    m.telemetry_mut().note_uploaded(5);
    m.drain_telemetry(&mut t);
    assert_eq!(t.swarm.uploaded_bytes, 5);
    assert_eq!(t.transport.disconnects_eviction, 1);
    assert_eq!(
        (
            t.transport.peers_now,
            t.transport.peers_tcp_now,
            t.transport.peers_utp_now
        ),
        (1, 0, 1)
    );
    assert_eq!(reject_count(&t, PreAdmissionRejectReason::DuplicateIp), 1);
    assert_eq!(
        reject_count(&t, PreAdmissionRejectReason::BannedOrBlocked),
        1
    );
    assert_eq!(
        reject_count(&t, PreAdmissionRejectReason::UnavailableTorrent),
        1
    );
    assert_eq!(
        reject_count(&t, PreAdmissionRejectReason::PendingDialRace),
        1
    );
    assert_eq!(t.transport.peer_disconnects_by_reason, [0; 8]);
    Ok(())
}

#[test]
fn candidates_report_new_vs_known_and_blocklist_hits() -> Res {
    let (mut m, tor) = (PeerManager::new(10, FamilyPolicy::default()), TorrentId(1));
    m.register_torrent(tor, None);
    m.set_torrent_state(tor, true, false);
    let mut bl = Blocklist::new(true);
    bl.reload(b"bad:10.9.0.0-10.9.255.255\n")?;
    let known = sock(0, 1);
    assert!(matches!(
        m.add_candidate(tor, known, PeerSource::Pex, &bl),
        Ok(true)
    ));
    assert!(matches!(
        m.add_candidate(tor, known, PeerSource::Lpd, &bl),
        Ok(false)
    ));
    let troll = sock(0, 2);
    for _ in 0..crate::peer::mgr::counts::MAX_STRIKES {
        m.strike_peer(tor, troll.ip())?;
    }
    assert!(matches!(
        m.add_candidate(tor, troll, PeerSource::Pex, &bl),
        Ok(false)
    ));
    let mut t = Telemetry::default();
    m.drain_telemetry(&mut t);
    assert_eq!(t.discovery.blocklist_hits, 0);
    assert!(
        m.add_candidate(tor, sock(9, 5), PeerSource::Pex, &bl)
            .is_err()
    );
    assert!(
        m.accept_connection(
            tor,
            sock(9, 6),
            TransportKind::Tcp,
            PeerDirection::Inbound,
            &bl
        )
        .is_err()
    );
    m.drain_telemetry(&mut t);
    assert_eq!(t.discovery.blocklist_hits, 2);
    assert_eq!(
        reject_count(&t, PreAdmissionRejectReason::BannedOrBlocked),
        1
    );
    assert_eq!(reason_count(&t, DisconnectReason::Banned), 0);
    Ok(())
}

#[test]
fn review_single_seed() -> Res {
    let mut m = PeerManager::new(200, FamilyPolicy::default());
    let (tor, bl, remote) = (TorrentId(1), Blocklist::new(false), sock(1, 1));
    m.register_torrent(tor, Some(50));
    m.set_torrent_state(tor, true, true);
    m.add_candidate(tor, remote, PeerSource::Tracker, &bl)?;
    let mut attempts = Vec::new();
    for t in 1..=3600 {
        if t % 300 == 0 {
            let _ = m.add_candidate(tor, remote, PeerSource::Tracker, &bl)?;
        }
        if !m.next_dial_candidates(t, 8, 5, &bl).is_empty() {
            attempts.push(t);
            let dir = PeerDirection::Outbound;
            let c = m.accept_connection(tor, remote, TransportKind::Utp, dir, &bl)?;
            let _ = m.disconnect(c.id);
            m.telemetry_mut()
                .record_disconnect(DisconnectReason::ChokeOrLimit);
            m.note_redundant_seed(tor, remote, dir, t);
        }
    }
    assert_eq!(attempts.len(), 3, "attempts={attempts:?}");
    let c_in = m.accept_connection(tor, remote, TransportKind::Tcp, PeerDirection::Inbound, &bl)?;
    let _ = m.disconnect(c_in.id);
    m.add_candidate(tor, sock(1, 2), PeerSource::Tracker, &bl)?;
    assert_eq!(m.next_dial_candidates(3601, 8, 5, &bl).len(), 1);
    m.set_torrent_state(tor, true, false);
    assert_eq!(m.next_dial_candidates(3607, 8, 5, &bl).len(), 2);
    let mut t = Telemetry::default();
    m.drain_telemetry(&mut t);
    let x = &t.transport;
    assert_eq!(
        (x.disconnects_redundant_seed, x.retries_after_redundant_seed),
        (3, 2)
    );
    assert_eq!((x.accepts_inbound, x.accepts_outbound), (1, 3));
    assert_eq!(reason_count(&t, DisconnectReason::ChokeOrLimit), 3);
    Ok(())
}

#[test]
fn redial_reasons_and_session_duration_buckets_track_and_undo() -> Res {
    let mut m = PeerManager::new(200, FamilyPolicy::default());
    let (tor, bl, a1, a2) = (TorrentId(1), Blocklist::new(false), sock(2, 1), sock(2, 2));
    m.register_torrent(tor, Some(50));
    m.set_torrent_state(tor, true, false);
    m.add_candidate(tor, a1, PeerSource::Tracker, &bl)?;
    m.add_candidate(tor, a2, PeerSource::Tracker, &bl)?;

    // First dial: Fresh for both, undo a2.
    let picked = m.next_dial_candidates(1000, 8, 5, &bl);
    assert_eq!(picked.len(), 2);
    m.undo_dial_attempt(tor, a2, 1000);
    let mut t = Telemetry::default();
    m.drain_telemetry(&mut t);
    assert_eq!(t.transport.peer_redials_by_reason, [1, 0, 0, 0]);

    // a1 ends with short zero-payload session -> ShortSessionBackoff on next dial.
    m.record_session_end(tor, a1, 2_000, 0);
    assert_eq!(m.next_dial_candidates(1010, 8, 5, &bl).len(), 2);
    m.drain_telemetry(&mut t);
    // a2 was undone so Fresh (+1), a1 had ShortSessionBackoff (+1).
    assert_eq!(t.transport.peer_redials_by_reason, [2, 1, 0, 0]);
    assert_eq!(
        t.transport.peer_session_duration_ms_buckets,
        [1, 0, 0, 0, 0, 0]
    );

    // a2 times out -> DialRetry on next dial.
    m.record_dial_timeout(tor, a2, 1015);
    let picked2 = m.next_dial_candidates(1025, 8, 5, &bl);
    assert!(picked2.iter().any(|(_, p, _)| p.socket_addr() == a2));
    m.drain_telemetry(&mut t);
    assert_eq!(
        t.transport
            .peer_redials_by_reason
            .get(RedialReason::DialRetry.index())
            .copied()
            .unwrap_or(0),
        1
    );
    Ok(())
}
