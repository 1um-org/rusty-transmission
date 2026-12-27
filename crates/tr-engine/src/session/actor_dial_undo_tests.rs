#![forbid(unsafe_code)]

use tr_codec::InfoHash;

use crate::net::proxy::ProxyConfig;
use crate::peer::{PeerDirection, PeerSource};
use crate::seams::ManualClock;
use crate::session::actor::WORK_CAPACITY;
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use crate::session::listeners::PENDING_PER_IP;
use crate::stats::telemetry::{PreAdmissionRejectReason, Telemetry};
use crate::torrent::{TorrentState, lifecycle::AddTorrentParams};

use super::{PeerAddr, STAGGERED_TCP_DELAY, SessionActor, UtpConnectionId};

#[test]
fn undialed_candidates_keep_no_attempt_stamp() -> Result<(), Box<dyn std::error::Error>> {
    let clock = ManualClock::new(2_000_000);
    let (mut actor, tmp) = make_actor(&clock, "dial-undo")?;
    let tid = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: InfoHash::from_bytes([0x55; 20]),
        metainfo: None,
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir: tmp.0.join("downloads").to_string_lossy().into_owned(),
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(true),
    })?;
    let entry = actor.inbox.state.torrents.torrents.get_mut(&tid);
    entry.ok_or("torrent")?.torrent.state = TorrentState::Running;
    let addr: std::net::SocketAddr = "10.1.0.1:6881".parse()?;
    let manager = &mut actor.network.manager;
    manager.register_torrent(tid, None);
    manager.set_torrent_state(tid, true, true);
    let blocklist = &actor.inbox.state.blocklist;
    manager.add_candidate(tid, addr, PeerSource::Tracker, blocklist)?;
    manager.note_redundant_seed(tid, addr, PeerDirection::Outbound, 0);
    actor.network.port = Some(tr_codec::Port::new(51413)?);
    actor.network.dial.proxy = Some(ProxyConfig::parse("socks5h://proxy.invalid:1080")?);
    actor.work.pending = WORK_CAPACITY;

    actor.dial_peers();

    let manager = &mut actor.network.manager;
    let stamp = manager.swarm(tid).and_then(|s| s.candidates.get(&addr));
    assert_eq!(stamp.map(|c| c.last_attempt_sec), Some(0));
    let mut tel = Telemetry::default();
    manager.drain_telemetry(&mut tel);
    assert_eq!(tel.transport.retries_after_redundant_seed, 0);
    assert_eq!(tel.transport.peer_redials_by_reason, [0; 4]);

    // Banned peers are never picked, so they are not stamped either.
    for _ in 0..3 {
        let wire = crate::session::peer_strikes::StrikeReason::Wire;
        let strikes = &mut actor.network.strikes;
        strikes.record_strike(addr.ip(), 0, wire);
    }
    assert!(actor.next_dial_candidates(2_000).is_empty());
    actor.network.strikes = Default::default();

    // A moving torrent must not be picked at all, or its unstamped peers hog every pulse.
    let entry = actor.inbox.state.torrents.torrents.get_mut(&tid);
    let torrent = &mut entry.ok_or("torrent")?.torrent;
    torrent.state = TorrentState::Relocating(crate::disk::MoveJournal {
        info_hash: torrent.info_hash,
        source_root: tmp.0.clone(),
        destination_root: tmp.0.clone(),
        files: Vec::new(),
        phase: crate::disk::MovePhase::Copying,
    });
    assert!(actor.next_dial_candidates(2_000).is_empty());
    let swarm = actor.network.manager.swarm(tid);
    let stamp = swarm.and_then(|s| s.candidates.get(&addr));
    assert_eq!(stamp.map(|c| c.last_attempt_sec), Some(0));

    // The same peer is picked once nothing excludes it.
    let entry = actor.inbox.state.torrents.torrents.get_mut(&tid);
    entry.ok_or("torrent")?.torrent.state = TorrentState::Running;
    assert_eq!(actor.next_dial_candidates(2_000).len(), 1);

    // Single uTP failure immediately prefers TCP for 2h.
    actor.note_utp_failed(addr, 2_000);
    assert!(actor.prefers_tcp(addr, 2_000));
    assert!(actor.prefers_tcp(addr, 2_000 + 2 * 3600 - 1));
    assert!(!actor.prefers_tcp(addr, 2_000 + 2 * 3600));
    Ok(())
}

fn queue_staggered_dial(
    actor: &mut SessionActor,
    download_dir: String,
) -> Result<(InfoHash, PeerAddr), Box<dyn std::error::Error>> {
    let hash = InfoHash::from_bytes([0x56; 20]);
    let tid = actor.inbox.state.torrents.add(AddTorrentParams {
        info_hash: hash,
        metainfo: None,
        resume_bytes: None,
        is_new_torrent: false,
        ctor_paused: Some(false),
        download_dir,
        incomplete_dir: None,
        now_unix: 100,
        has_local_data_override: Some(true),
    })?;
    let entry = actor.inbox.state.torrents.torrents.get_mut(&tid);
    entry.ok_or("torrent")?.torrent.state = TorrentState::Running;
    actor.network.port = Some(tr_codec::Port::new(51413)?);
    let peer = PeerAddr::new("192.0.2.1:6881".parse()?)?;
    let id = UtpConnectionId(1);
    actor.network.dial.waiting.insert(id, (hash, peer, false));
    let started = tokio::time::Instant::now() - STAGGERED_TCP_DELAY;
    actor
        .network
        .handshakes
        .note_utp_dial_started(id, hash, peer, started);
    Ok((hash, peer))
}

fn pending_dial_races(actor: &mut SessionActor) -> Option<u64> {
    let mut telemetry = Telemetry::default();
    actor.network.manager.drain_telemetry(&mut telemetry);
    telemetry
        .transport
        .pre_admission_rejects_by_reason
        .get(PreAdmissionRejectReason::PendingDialRace.index())
        .copied()
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn staggered_dial_retries_after_per_ip_quota_frees() -> Result<(), Box<dyn std::error::Error>>
{
    let clock = ManualClock::new(2_000_000);
    let (mut actor, tmp) = make_actor(&clock, "dial-staggered-quota")?;
    let (hash, peer) = queue_staggered_dial(&mut actor, tmp.0.to_string_lossy().into_owned())?;
    let key = (hash, peer.socket_addr());
    let ip = key.1.ip();
    let expires = tokio::time::Instant::now() + super::HANDSHAKE_TIMEOUT;
    let (release, released) = tokio::sync::oneshot::channel::<()>();
    let handshakes = &mut actor.network.handshakes;
    assert!(handshakes.try_start_peer(ip, true, expires, async move {
        let _ = released.await;
        Err(std::io::Error::other("test slot released").into())
    })?);
    for _ in 1..PENDING_PER_IP {
        assert!(handshakes.try_start_peer(ip, true, expires, std::future::pending())?);
    }
    assert!(!handshakes.can_accept_peer(ip, false));

    actor.dial_staggered_utp_fallbacks();
    assert!(!actor.network.handshakes.has_outbound(&key));

    release.send(()).map_err(|()| "release receiver dropped")?;
    assert!(actor.network.handshakes.join_next().await.is_some());
    assert!(actor.network.handshakes.can_accept_peer(ip, false));
    actor.dial_staggered_utp_fallbacks();
    assert!(actor.network.handshakes.has_outbound(&key));
    actor.dial_staggered_utp_fallbacks();
    assert_eq!(pending_dial_races(&mut actor), Some(0));
    actor.network.handshakes.shutdown().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn staggered_dial_counts_pending_conflict_once_even_when_full()
-> Result<(), Box<dyn std::error::Error>> {
    let clock = ManualClock::new(2_000_000);
    let (mut actor, tmp) = make_actor(&clock, "dial-staggered-conflict")?;
    let (hash, peer) = queue_staggered_dial(&mut actor, tmp.0.to_string_lossy().into_owned())?;
    let key = (hash, peer.socket_addr());
    let expires = tokio::time::Instant::now() + super::HANDSHAKE_TIMEOUT;
    let handshakes = &mut actor.network.handshakes;
    assert!(handshakes.try_start_outbound(key, expires, std::future::pending())?);
    for i in 0..512u16 {
        if handshakes.is_full_for(false) {
            break;
        }
        let [hi, lo] = i.to_be_bytes();
        let ip = std::net::Ipv4Addr::new(10, 0, hi, lo).into();
        assert!(handshakes.try_start_peer(ip, false, expires, std::future::pending())?);
    }
    assert!(handshakes.is_full_for(false));

    actor.dial_staggered_utp_fallbacks();
    actor.dial_staggered_utp_fallbacks();
    assert_eq!(pending_dial_races(&mut actor), Some(1));
    actor.network.handshakes.shutdown().await;
    Ok(())
}
