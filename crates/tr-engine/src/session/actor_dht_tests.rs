use std::{io, net::SocketAddr, time::Duration};

use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery, KrpcReply};
use tr_codec::{InfoHash, Port, json::Value, wire::BT_PROTOCOL_HEADER};

use crate::discovery::dht::DHT_COMMAND_CAPACITY;
use crate::discovery::{DiscoveryPolicy, DiscoveryToggles};
use crate::error::EngineError;
use crate::net::{bind::BindAddresses, proxy::ProxyConfig, udp_mux::UdpTx};
use crate::peer::PeerAddr;
use crate::seams::{ManualClock, PrivacyProfile};
use crate::session::actor::SessionActor;
use crate::session::actor::actor_metadata::{
    MetadataDiskDone, MetadataInstallDone, MetadataKey, MetadataResult,
};
use crate::session::actor::actor_verify::post::memleak_tests::{attach_fext_seed_peer, make_actor};
use crate::session::actor::{actor_dial::DialDone, actor_work::Completion};
use crate::session::listeners::dht_event_channel;
use crate::session::on_peer::PeerBook;
use crate::session::settings::SettingsChange;
use crate::torrent::magnet_dl::MagnetDownload;

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn drive_paused<T>(fut: impl std::future::Future<Output = io::Result<T>>) -> io::Result<T> {
    tokio::pin!(fut);
    let limit = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        tokio::select! {
            biased;
            out = &mut fut => return out,
            () = tokio::task::yield_now() => {
                if std::time::Instant::now() >= limit {
                    return Err(io::Error::new(io::ErrorKind::TimedOut, "setup"));
                }
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }
}

async fn accept_connect(ln: &TcpListener) -> io::Result<TcpStream> {
    let (mut s, mut req) = (ln.accept().await?.0, Vec::new());
    while !req.ends_with(b"\r\n\r\n") && req.len() < 4096 {
        req.push(s.read_u8().await?);
    }
    Ok(s)
}

async fn finish_proxy(mut s: TcpStream) -> io::Result<TcpStream> {
    s.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await?;
    let mut head = [0u8; 20];
    s.read_exact(&mut head).await?;
    assert!(head != BT_PROTOCOL_HEADER);
    Ok(s)
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn proxy_handshake_and_tunnel_timeouts_plan_no_plaintext_retry() -> TestResult {
    let (mut a, tmp) = make_actor(&ManualClock::new(200_000), "proxy-to")?;
    let (_tid, pid, _srv) = attach_fext_seed_peer(
        &mut a,
        tmp.0.join("downloads").to_string_lossy().into_owned(),
    )
    .await?;
    let ln = TcpListener::bind("127.0.0.1:0").await?;
    a.network.dial.proxy = Some(ProxyConfig::parse(&format!(
        "http://127.0.0.1:{}",
        ln.local_addr()?.port()
    ))?);
    let (hash, peer) = (
        InfoHash::from_bytes([0x55; 20]),
        PeerAddr::new(SocketAddr::from(([127, 0, 0, 2], 51413)))?,
    );
    let is_to = |d: &DialDone| matches!(&d.result, Err(EngineError::Io(e)) if e.kind() == io::ErrorKind::TimedOut);
    for (enc, ok, delay, min_s) in [
        ("preferred", true, Duration::from_secs(25), 55),
        ("required", true, Duration::ZERO, 30),
        ("preferred", false, Duration::ZERO, 30),
    ] {
        a.inbox
            .config
            .raw_settings
            .as_object_mut()
            .ok_or("obj")?
            .insert("encryption".into(), Value::from(enc));
        let t0 = tokio::time::Instant::now();
        assert!(a.dial_tcp(peer, hash)?);
        let s = drive_paused(accept_connect(&ln)).await?;
        if !delay.is_zero() {
            tokio::time::sleep(delay).await;
        }
        let _held = if ok {
            drive_paused(finish_proxy(s)).await?
        } else {
            s
        };
        let ev = a.work.completed.recv().await;
        a.work.pending = a.work.pending.saturating_sub(1);
        let Some(Completion::Dial(done)) = ev else {
            return Err("expected Dial".into());
        };
        assert!(t0.elapsed() >= Duration::from_secs(min_s) && is_to(&done) && done.retry.is_none());
        a.network.dial.in_flight_proxy.remove(&done.target);
    }
    a.disconnect(pid);
    tokio::join!(
        a.work.tasks.shutdown(),
        a.network.sockets.shutdown(),
        a.network.tasks.shutdown()
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn dht_retry_due_on_the_sweep_page_is_sent_once() -> TestResult {
    const NOW: i64 = 1_000;
    let (mut a, tmp) = make_actor(&ManualClock::new(1_000_000), "dht-overlap")?;
    let ((tx, rx), udp, dns) = (
        dht_event_channel(),
        a.network.udp.tx.clone(),
        a.network.dns.clone(),
    );
    let (dir, seams, tasks) = (
        &a.inbox.state.dirs.config,
        &a.inbox.seams,
        &mut a.network.tasks,
    );
    let prof = PrivacyProfile::UpstreamCompat;
    let (pol, dht) =
        PeerBook::start_test_dht(prof, "127.0.0.1", 8, dir, seams, udp, tx, tasks, dns, false)?;
    (a.network.discovery.policy, a.network.discovery.dht) = (pol, Some(dht.clone()));
    let port = Port::new(51413)?;
    (a.network.dht, a.network.port) = (rx, Some(port));
    let hash = InfoHash::from_bytes([7; 20]);
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let params = PeerBook::add_params(hash, None, &dl, 1_000);
    let _ = a.inbox.state.torrents.add(params)?;
    let sched = &mut a.network.local.dht;
    sched.admit.refuse(hash, NOW - 60, &mut sched.due);
    a.announce_dht();
    // Nothing yields, so the DHT task drains nothing: leave exactly one free slot.
    for _ in 1..DHT_COMMAND_CAPACITY {
        assert!(
            dht.announce_torrent(InfoHash::from_bytes([1; 20]), port, false)
                .is_some()
        );
    }
    a.announce_dht_page();
    let sched = &a.network.local.dht;
    assert_eq!(sched.admit.pending.len(), 1);
    assert!(sched.admit.retry.is_empty());
    let cooled = NOW + PeerBook::DHT_TORRENT_INTERVAL_SECS;
    assert_eq!(sched.due.get(&hash), Some(&cooled));
    a.network.discovery.dht = None;
    tokio::join!(a.network.tasks.shutdown(), a.work.tasks.shutdown());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn review_metadata_transition() -> TestResult {
    let clock = ManualClock::new(1_000_000);
    let (mut a, tmp) = make_actor(&clock, "late-metadata")?;
    let prof = PrivacyProfile::VpnNetns;
    a.inbox.config.profile = prof;
    let ((udp, mut queue), (peers, events), dns) =
        (UdpTx::channel(), dht_event_channel(), a.network.dns.clone());
    let (dir, seams, tasks) = (
        &a.inbox.state.dirs.config,
        &a.inbox.seams,
        &mut a.network.tasks,
    );
    let (policy, dht) = PeerBook::start_test_dht(
        prof, "0.0.0.0", 300, dir, seams, udp, peers, tasks, dns, true,
    )?;
    (a.network.discovery.policy, a.network.discovery.dht) = (policy, Some(dht.clone()));
    (a.network.dht, a.network.port) = (events, Some(Port::new(51413)?));
    let (remote, wait) = ("127.0.0.1:7001".parse()?, Duration::from_secs(1));
    let reply = |tid, token| KrpcMessage {
        tid,
        body: KrpcBody::Reply(KrpcReply {
            id: [42; 20],
            token,
            ..Default::default()
        }),
    };
    dht.add_node(remote);
    for _ in 0..2 {
        let p = tokio::time::timeout(wait, queue.recv())
            .await?
            .ok_or("boot")?;
        let msg = reply(KrpcMessage::decode(&p.payload)?.tid, None).encode()?;
        dht.handle_packet(remote, msg);
    }
    let hash = InfoHash::from_bytes([7; 20]);
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let id = a
        .inbox
        .state
        .torrents
        .add(PeerBook::add_params(hash, None, &dl, 1000))?;
    let entry = a.inbox.state.torrents.torrents.get(&id).ok_or("tor")?;
    let generation = entry.torrent.verify_generation;
    a.announce_dht();
    a.announce_dht_page();
    assert!(a.telemetry.discovery.dht_effective_running);
    let pkt = tokio::time::timeout(wait, queue.recv()).await?.ok_or("q")?;
    let q = KrpcMessage::decode(&pkt.payload)?;
    assert!(
        matches!(q.body, KrpcBody::Query(KrpcQuery::GetPeers { info_hash, .. }) if info_hash == hash)
    );
    let mag = MagnetMetainfo {
        info_hash: Some(hash),
        ..Default::default()
    };
    let res = MetadataResult {
        download: MagnetDownload::new(mag, 1024)?,
        metainfo: Ok(PeerBook::sample_meta(7, true)),
    };
    let key = MetadataKey {
        peer: None,
        torrent: id,
        hash,
        generation,
        size: 1024,
    };
    let done = MetadataInstallDone {
        key,
        result: Ok(res),
    };
    a.finish_metadata(MetadataDiskDone::Install(Box::new(done)));
    assert!(!a.telemetry.discovery.dht_effective_running && queue.is_empty());
    clock.advance(Duration::from_secs(1));
    dht.handle_packet(remote, reply(q.tid, Some(vec![1, 2, 3])).encode()?);
    assert!(
        tokio::time::timeout(Duration::from_millis(80), queue.recv())
            .await
            .is_err()
    );
    a.network.discovery.dht = None;
    drop(dht);
    tokio::join!(
        a.network.tasks.shutdown(),
        a.network.sockets.shutdown(),
        a.work.tasks.shutdown()
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn dht_toggle_resets_schedule_and_ignores_stale_admission() -> TestResult {
    let clock = ManualClock::new(1_000_000);
    let (mut a, tmp) = make_actor(&clock, "dht-toggle-reset")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let ((tx, rx), udp, dns) = (
        dht_event_channel(),
        a.network.udp.tx.clone(),
        a.network.dns.clone(),
    );
    let (dir, seams, tasks) = (
        &a.inbox.state.dirs.config,
        &a.inbox.seams,
        &mut a.network.tasks,
    );
    let prof = PrivacyProfile::UpstreamCompat;
    let (pol, dht) =
        PeerBook::start_test_dht(prof, "127.0.0.1", 8, dir, seams, udp, tx, tasks, dns, false)?;
    (a.network.discovery.policy, a.network.discovery.dht) = (pol, Some(dht));
    (a.network.dht, a.network.port) = (rx, Some(Port::new(51413)?));
    a.inbox
        .config
        .raw_settings
        .as_object_mut()
        .ok_or("obj")?
        .insert("dht_enabled".into(), Value::from(true));

    let hash = InfoHash::from_bytes([0x42; 20]);
    let _ = a
        .inbox
        .state
        .torrents
        .add(PeerBook::add_params(hash, None, &dl, 1_000))?;
    a.announce_dht();
    a.announce_dht_page();
    let first_due = 1_000 + PeerBook::DHT_TORRENT_INTERVAL_SECS;
    assert_eq!(a.network.local.dht.due.get(&hash), Some(&first_due));
    assert!(a.network.dht_runtime.active_torrents.contains_key(&hash));

    // Simulate an in-flight admission reply from the old handle.
    let (old_reply_tx, old_reply_rx) = tokio::sync::oneshot::channel();
    a.network.local.dht.admit.pending.push((hash, old_reply_rx));

    let toggle = |a: &SessionActor, enabled: bool| {
        let mut raw = a.inbox.config.raw_settings.clone();
        raw.as_object_mut()
            .map(|m| m.insert("dht_enabled".into(), Value::from(enabled)));
        SettingsChange {
            raw,
            rebind: false,
            network_flags_changed: true,
        }
    };
    let off = toggle(&a, false);
    a.apply_settings(off).await?;
    let on = toggle(&a, true);
    a.apply_settings(on).await?;

    assert!(
        a.network.local.dht.due.is_empty(),
        "dht_due survived toggle"
    );
    assert!(
        a.network.dht_runtime.active_torrents.is_empty(),
        "active_torrents survived toggle"
    );
    // Old handle's refusal arrives after re-enable and must be ignored.
    let _ = old_reply_tx.send(false);
    clock.advance(Duration::from_secs(1));
    a.announce_dht_page();
    assert!(
        a.network.local.dht.admit.failures.is_empty(),
        "stale admission reply affected new handle"
    );
    let second_due = 1_001 + PeerBook::DHT_TORRENT_INTERVAL_SECS;
    assert_eq!(
        a.network.local.dht.due.get(&hash),
        Some(&second_due),
        "next page must announce immediately after toggle"
    );
    a.network.discovery.dht = None;
    tokio::join!(a.network.tasks.shutdown(), a.work.tasks.shutdown());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn announce_dht_page_cooldown_idle_suspend_cancel_and_tracker_first() -> TestResult {
    let clock = ManualClock::new(1_000_000);
    let (mut a, tmp) = make_actor(&clock, "dht-cd")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let ((tx, rx), udp, dns) = (
        dht_event_channel(),
        a.network.udp.tx.clone(),
        a.network.dns.clone(),
    );
    let (dir, seams, tasks) = (
        &a.inbox.state.dirs.config,
        &a.inbox.seams,
        &mut a.network.tasks,
    );
    let prof = PrivacyProfile::UpstreamCompat;
    let (pol, dht) =
        PeerBook::start_test_dht(prof, "127.0.0.1", 8, dir, seams, udp, tx, tasks, dns, false)?;
    (a.network.discovery.policy, a.network.discovery.dht) = (pol, Some(dht.clone()));
    (a.network.dht, a.network.port) = (rx, Some(Port::new(51413)?));
    a.announce_dht_page();
    assert!(!a.telemetry.discovery.dht_effective_running && !dht.is_active());

    let (pub_m, priv_m) = (
        PeerBook::sample_meta(1, false),
        PeerBook::sample_meta(2, true),
    );
    let (pub_h, priv_h) = (pub_m.info_hash.ok_or("h1")?, priv_m.info_hash.ok_or("h2")?);
    let _ = a
        .inbox
        .state
        .torrents
        .add(PeerBook::add_params(priv_h, Some(priv_m), &dl, 1_000))?;
    a.announce_dht_page();
    assert!(!a.telemetry.discovery.dht_effective_running);

    let pub_id =
        a.inbox
            .state
            .torrents
            .add(PeerBook::add_params(pub_h, Some(pub_m), &dl, 1_000))?;
    for (step, want) in [(0, 1_000), (1_499, 1_000), (1, 2_500)] {
        if step > 0 {
            clock.advance(Duration::from_secs(step));
        }
        a.announce_dht();
        a.announce_dht_page();
        assert!(a.telemetry.discovery.dht_effective_running && dht.is_active());
        let want_due = want + PeerBook::DHT_TORRENT_INTERVAL_SECS;
        assert_eq!(a.network.local.dht.due.get(&pub_h), Some(&want_due));
        assert!(!a.network.local.dht.due.contains_key(&priv_h));
    }
    a.inbox.state.torrents.stop(pub_id, 2_500, true)?;
    a.announce_dht_page();
    assert!(!a.telemetry.discovery.dht_effective_running);
    assert!(!a.network.local.dht.due.contains_key(&pub_h));
    let _ = a.inbox.state.torrents.remove(pub_id, false, 2_500);
    let readd = PeerBook::add_params(pub_h, Some(PeerBook::sample_meta(1, true)), &dl, 2_500);
    let _ = a.inbox.state.torrents.add(readd)?;
    a.announce_dht_page();
    assert!(!a.telemetry.discovery.dht_effective_running);

    let cfg_obj = a.inbox.config.raw_settings.as_object_mut().ok_or("obj")?;
    cfg_obj.insert("tracker_first_magnets".into(), Value::from(true));
    let (m_trk, m_bare) = (InfoHash::from_bytes([3; 20]), InfoHash::from_bytes([4; 20]));
    let mut al = AnnounceList::new();
    al.add("http://tracker.example:80/announce", 0);
    let mag_t = MagnetMetainfo {
        info_hash: Some(m_trk),
        announce_list: al,
        ..Default::default()
    };
    let mag_b = MagnetMetainfo {
        info_hash: Some(m_bare),
        ..Default::default()
    };
    a.inbox.state.magnets.insert(m_trk, mag_t);
    a.inbox.state.magnets.insert(m_bare, mag_b);
    for h in [m_trk, m_bare] {
        let _ = a
            .inbox
            .state
            .torrents
            .add(PeerBook::add_params(h, None, &dl, 2_500))?;
    }
    a.announce_dht_page();
    assert!(a.telemetry.discovery.dht_effective_running);
    let due = &a.network.local.dht.due;
    assert!(!due.contains_key(&m_trk) && due.contains_key(&m_bare));
    a.network.discovery.dht = None;
    tokio::join!(a.network.tasks.shutdown(), a.work.tasks.shutdown());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn dht_sweep_reaches_torrents_past_one_announce_interval() -> TestResult {
    const TORRENTS: u32 = 4_200;
    let clock = ManualClock::new(1_000_000);
    let (mut a, tmp) = make_actor(&clock, "dht-sweep")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let ((tx, rx), udp, dns) = (
        dht_event_channel(),
        a.network.udp.tx.clone(),
        a.network.dns.clone(),
    );
    let (dir, seams, tasks) = (
        &a.inbox.state.dirs.config,
        &a.inbox.seams,
        &mut a.network.tasks,
    );
    let prof = PrivacyProfile::UpstreamCompat;
    let (pol, dht) =
        PeerBook::start_test_dht(prof, "127.0.0.1", 8, dir, seams, udp, tx, tasks, dns, false)?;
    (a.network.discovery.policy, a.network.discovery.dht) = (pol, Some(dht));
    (a.network.dht, a.network.port) = (rx, Some(Port::new(51413)?));
    let hashes: Vec<_> = (0..TORRENTS)
        .map(|i| {
            let mut bytes = [9; 20];
            bytes[..4].copy_from_slice(&i.to_be_bytes());
            InfoHash::from_bytes(bytes)
        })
        .collect();
    for &h in &hashes {
        let params = PeerBook::add_params(h, None, &dl, 1_000);
        let _ = a.inbox.state.torrents.add(params)?;
    }
    // Production cadence: a page every 500 ms, `announce_dht` every 60 s.
    for tick in 0..300 {
        if tick % 120 == 0 {
            a.announce_dht();
        }
        a.announce_dht_page();
    }
    let missed = hashes
        .iter()
        .filter(|h| !a.network.local.dht.due.contains_key(*h))
        .count();
    assert_eq!(missed, 0, "torrents never announced");
    a.network.discovery.dht = None;
    tokio::join!(a.network.tasks.shutdown(), a.work.tasks.shutdown());
    Ok(())
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn dht_announces_refused_by_queue_and_search_table_are_retried() -> TestResult {
    const TORRENTS: u32 = 1_100;
    const SEARCH_SLOTS: usize = 1_024;
    let clock = ManualClock::new(1_000_000);
    let (mut a, tmp) = make_actor(&clock, "dht-admit")?;
    let prof = PrivacyProfile::VpnNetns;
    a.inbox.config.profile = prof;
    let ((udp, mut queue), (peers, events), dns) =
        (UdpTx::channel(), dht_event_channel(), a.network.dns.clone());
    let (dir, seams, tasks) = (
        &a.inbox.state.dirs.config,
        &a.inbox.seams,
        &mut a.network.tasks,
    );
    let (policy, dht) = PeerBook::start_test_dht(
        prof, "0.0.0.0", 300, dir, seams, udp, peers, tasks, dns, true,
    )?;
    (a.network.discovery.policy, a.network.discovery.dht) = (policy, Some(dht.clone()));
    (a.network.dht, a.network.port) = (events, Some(Port::new(51413)?));
    let remote = "127.0.0.1:7001".parse()?;
    dht.add_node(remote);
    for _ in 0..2 {
        let packet = queue.recv().await.ok_or("boot")?;
        let reply = KrpcMessage {
            tid: KrpcMessage::decode(&packet.payload)?.tid,
            body: KrpcBody::Reply(KrpcReply {
                id: [42; 20],
                ..Default::default()
            }),
        };
        dht.handle_packet(remote, reply.encode()?);
    }
    tokio::time::sleep(Duration::from_millis(10)).await;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    for i in 0..TORRENTS {
        let mut bytes = [9; 20];
        bytes[..4].copy_from_slice(&i.to_be_bytes());
        let params = PeerBook::add_params(InfoHash::from_bytes(bytes), None, &dl, 1_000);
        let _ = a.inbox.state.torrents.add(params)?;
    }
    let admitted = |a: &SessionActor| {
        let sched = &a.network.local.dht;
        sched.due.len() - sched.admit.failures.len() - sched.admit.pending.len()
    };
    // Without yielding, the 256-command queue fills after eight pages.
    a.announce_dht();
    for _ in 0..10 {
        a.announce_dht_page();
    }
    assert_eq!(a.network.local.dht.admit.pending.len(), 256);
    assert_eq!(a.network.local.dht.admit.failures.len(), 64);
    // Five seconds stays under the request timeout, so no search frees its slot.
    clock.advance(Duration::from_secs(5));
    for _ in 0..60 {
        tokio::time::sleep(Duration::from_millis(1)).await;
        a.announce_dht_page();
        while queue.try_recv().is_ok() {}
    }
    assert_eq!(admitted(&a), SEARCH_SLOTS);
    assert_eq!(
        a.network.local.dht.admit.failures.len(),
        TORRENTS as usize - SEARCH_SLOTS
    );
    // Removing torrents frees search slots, and every refused hash then gets in.
    // The 1 ms sleeps stay short of the DHT task's 1 s timeout tick.
    const REMOVED: usize = 100;
    let ids: Vec<_> = a.inbox.state.torrents.torrents.keys().copied().collect();
    for &id in ids.iter().take(REMOVED) {
        let _ = a.inbox.state.torrents.remove(id, false, 1_000);
    }
    clock.advance(Duration::from_secs(300));
    for _ in 0..20 {
        a.announce_dht_page();
        tokio::time::sleep(Duration::from_millis(1)).await;
        while queue.try_recv().is_ok() {}
    }
    a.announce_dht_page();
    assert!(a.network.local.dht.admit.failures.is_empty());
    assert_eq!(admitted(&a), TORRENTS as usize - REMOVED);
    a.network.discovery.dht = None;
    drop(dht);
    tokio::join!(
        a.network.tasks.shutdown(),
        a.network.sockets.shutdown(),
        a.work.tasks.shutdown()
    );
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn dht_sweep_ends_while_torrents_keep_arriving() -> TestResult {
    let clock = ManualClock::new(1_000_000);
    let (mut a, tmp) = make_actor(&clock, "dht-bound")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let ((tx, rx), udp, dns) = (
        dht_event_channel(),
        a.network.udp.tx.clone(),
        a.network.dns.clone(),
    );
    let (dir, seams, tasks) = (
        &a.inbox.state.dirs.config,
        &a.inbox.seams,
        &mut a.network.tasks,
    );
    let prof = PrivacyProfile::UpstreamCompat;
    let (pol, dht) =
        PeerBook::start_test_dht(prof, "127.0.0.1", 8, dir, seams, udp, tx, tasks, dns, false)?;
    (a.network.discovery.policy, a.network.discovery.dht) = (pol, Some(dht));
    (a.network.dht, a.network.port) = (rx, Some(Port::new(51413)?));
    let mut next = 0u32;
    let mut add = |a: &mut SessionActor, count: u32| -> TestResult {
        for _ in 0..count {
            let mut bytes = [9; 20];
            bytes[..4].copy_from_slice(&next.to_be_bytes());
            next += 1;
            let params = PeerBook::add_params(InfoHash::from_bytes(bytes), None, &dl, 1_000);
            let _ = a.inbox.state.torrents.add(params)?;
        }
        Ok(())
    };
    add(&mut a, 100)?;
    a.announce_dht();
    let mut pages = 0;
    while a.network.local.dht.sweeping && pages < 10 {
        add(&mut a, 40)?;
        a.announce_dht_page();
        pages += 1;
    }
    assert_eq!(
        pages, 4,
        "sweep must stop at the newest torrent at its start"
    );
    a.network.discovery.dht = None;
    tokio::join!(a.network.tasks.shutdown(), a.work.tasks.shutdown());
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn reconcile_dht_ignores_raw_setting_when_policy_disables_dht() -> TestResult {
    let clock = ManualClock::new(1_000_000);
    let (mut a, tmp) = make_actor(&clock, "dht-policy-only")?;
    let dl = tmp.0.join("downloads").to_string_lossy().into_owned();
    let ((tx, rx), udp, dns) = (
        dht_event_channel(),
        a.network.udp.tx.clone(),
        a.network.dns.clone(),
    );
    let (dir, seams, tasks) = (
        &a.inbox.state.dirs.config,
        &a.inbox.seams,
        &mut a.network.tasks,
    );
    let prof = PrivacyProfile::UpstreamCompat;
    let (_pol, dht) =
        PeerBook::start_test_dht(prof, "127.0.0.1", 8, dir, seams, udp, tx, tasks, dns, false)?;
    let binds = BindAddresses::parse("127.0.0.1", "", prof)?;
    let mut toggles = DiscoveryToggles::defaults_for(prof);
    toggles.dht = false;
    let policy_off = DiscoveryPolicy::new(prof, binds, toggles);
    (a.network.discovery.policy, a.network.discovery.dht) = (policy_off, Some(dht.clone()));
    (a.network.dht, a.network.port) = (rx, Some(Port::new(51413)?));
    a.inbox
        .config
        .raw_settings
        .as_object_mut()
        .ok_or("obj")?
        .insert("dht_enabled".into(), Value::from(true));

    let hash = InfoHash::from_bytes([0x77; 20]);
    let _ = a
        .inbox
        .state
        .torrents
        .add(PeerBook::add_params(hash, None, &dl, 1_000))?;
    a.reconcile_dht();
    assert!(
        !a.network.dht_runtime.effective_running
            && !a.telemetry.discovery.dht_effective_running
            && !dht.is_active(),
        "DHT must stay stopped when policy disables it even if raw dht_enabled is true"
    );
    a.network.discovery.dht = None;
    tokio::join!(a.network.tasks.shutdown(), a.work.tasks.shutdown());
    Ok(())
}
