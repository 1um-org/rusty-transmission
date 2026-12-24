//! Network replacement and final tracker dispatch without live sockets.

use super::*;
use crate::peer::{PeerAddr, PeerDirection, TransportKind};
use crate::seams::ManualClock;
use crate::session::EngineHandleError;
use crate::session::actor::actor_discovery::{Dispatched, TrackerJob};
use crate::session::actor::actor_fetch::Operation;
use crate::session::actor::actor_remove_tests::add_seeding;
use crate::session::actor::actor_verify::post::memleak_tests::make_actor;
use tr_codec::metainfo::AnnounceList;

type R<T = ()> = Result<T, Box<dyn std::error::Error>>;
const NOW: i64 = 200_000_000;

fn seeded(tag: &str) -> R<(SessionActor, impl Drop, crate::torrent::TorrentId, InfoHash)> {
    let (mut actor, tmp) = make_actor(&ManualClock::new(NOW), tag)?;
    let id = add_seeding(&mut actor, tmp.0.join("downloads").to_string_lossy().into())?;
    actor.register_torrents();
    let entries = &actor.inbox.state.torrents.torrents;
    let hash = entries.get(&id).ok_or("entry")?.torrent.info_hash;
    Ok((actor, tmp, id, hash))
}

#[tokio::test(start_paused = true)]
async fn network_epoch_ids_and_started_survive_rebind_and_rollback() -> R {
    let (mut actor, _tmp, id, hash) = seeded("epoch-ids")?;
    let list = AnnounceList::from_tiers(&[vec!["udp://tracker.example:80/tr".into()]]);
    let ann = &mut actor.network.discovery.announcer;
    *ann = crate::discovery::announcer::Announcer::new(false);
    ann.register(hash, &list, NOW);
    ann.queue_event(hash, AnnounceEvent::Started, NOW);
    let mut ids = std::collections::BTreeSet::new();
    for step in 0..3 {
        if step == 1 {
            actor
                .rebind_network(actor.inbox.config.raw_settings.clone())
                .await?;
        } else if step == 2 {
            actor.rollback_network(None).await;
        }
        let ann = &mut actor.network.discovery.announcer;
        let due = ann.tick(NOW).announces.pop().ok_or("started")?;
        assert_eq!(due.event, AnnounceEvent::Started);
        let manager = &mut actor.network.manager;
        for _ in 0..2 {
            let conn = manager.accept_connection(
                id,
                "10.1.0.2:51413".parse()?,
                TransportKind::Tcp,
                PeerDirection::Outbound,
                &actor.inbox.state.blocklist,
            )?;
            assert!(ids.insert(conn.id));
            manager.disconnect(conn.id);
        }
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn network_epoch_old_dial_cannot_attach_or_clear_new_marker() -> R {
    use crate::peer::handshake::{HandshakeCrypto, HandshakeOutcome, HandshakeTorrent};
    use crate::peer::utp::{UtpConnectionId, UtpStream, command_channel};
    use crate::session::actor::{actor_dial::DialDone, actor_network::HandshakeReady};
    use tr_codec::PeerId;

    let (mut actor, _tmp, id, hash) = seeded("epoch-dial")?;
    let target = (hash, "10.1.0.2:51413".parse()?);
    let peer = PeerAddr::new(target.1)?;
    let old = actor.network.local.generation;
    actor.rollback_network(None).await;
    assert_ne!(old, actor.network.local.generation);
    actor.network.dial.in_flight_proxy.insert(target);
    for generation in [old, actor.network.local.generation] {
        let current = generation != old;
        let cid = UtpConnectionId(42);
        let (stream, _feed) = UtpStream::channel(cid, command_channel().0);
        let transport =
            crate::peer::io::PeerTransport::utp(stream, peer, crate::net::FamilyPolicy::V4Only)?;
        let outcome = HandshakeOutcome {
            torrent: HandshakeTorrent {
                torrent: id,
                info_hash: hash,
                peer_id: PeerId([1; 20]),
                private: false,
            },
            peer,
            peer_id: PeerId([2; 20]),
            flags: Default::default(),
            transport: TransportKind::Utp,
            direction: PeerDirection::Outbound,
            crypto: HandshakeCrypto::Plaintext,
            buffered: Default::default(),
        };
        actor.finish_dial(DialDone {
            generation,
            target,
            result: Ok(HandshakeReady {
                outcome,
                transport,
                utp: Some(cid),
            }),
            retry: None,
            proxy_ok: Some(true),
        });
        assert_eq!(
            actor.network.manager.total_connected(),
            usize::from(current)
        );
        assert_eq!(
            actor.network.dial.in_flight_proxy.contains(&target),
            !current
        );
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum InFlight {
    Announce,
    Cancelled,
    Scrape,
}

/// Close sends Stopped to the tracker that got the last announce, whatever was in flight.
#[tokio::test(start_paused = true)]
async fn network_epoch_http_stopped_at_close() -> R {
    for event in [AnnounceEvent::Started, AnnounceEvent::Completed] {
        for state in [InFlight::Announce, InFlight::Cancelled, InFlight::Scrape] {
            close_with(event, state)?;
        }
    }
    Ok(())
}

fn close_with(event: AnnounceEvent, state: InFlight) -> R {
    let (mut actor, _tmp, _, hash) = seeded("epoch-close")?;
    actor.network.port = Some(tr_codec::Port::new(51413)?);
    let ann = &mut actor.network.discovery.announcer;
    // Only an ".../announce" URL has a scrape, and a new tier sends that first.
    let path = if state == InFlight::Scrape {
        "announce"
    } else {
        "tr"
    };
    let tier = ["tracker", "backup"].map(|host| format!("http://{host}.example/{path}"));
    let first = tier[0].clone();
    ann.register(hash, &AnnounceList::from_tiers(&[tier.into()]), NOW);
    ann.queue_event(hash, event, NOW);
    let mut due = ann.tick(NOW);
    let mut late = due.announces.pop();
    assert_eq!(
        (late.is_some(), due.scrapes.len()),
        match state {
            InFlight::Scrape => (false, 1),
            _ => (true, 0),
        }
    );
    if state == InFlight::Cancelled {
        let job = TrackerJob::Announce(late.take().ok_or("job")?, Dispatched::pending());
        actor.apply_http_result(
            Operation::Tracker(job),
            Err(EngineHandleError::Closed.into()),
        );
    }
    let stopped = actor.prepare_stopped();
    let jobs = stopped.jobs.get(&hash).ok_or("missing Stopped")?;
    assert!(matches!(
        jobs.as_slice(),
        [StopJob::Http(job)] if job.url.contains("event=stopped") && job.url.starts_with(&first)
    ));
    let ann = &mut actor.network.discovery.announcer;
    if let Some(old) = late {
        assert!(!ann.finish_announce(
            &old,
            Ok(Default::default()),
            NOW,
            &mut actor.inbox.seams.rng
        ));
    }
    assert!(ann.tracker_error(hash).is_none());
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn network_epoch_only_current_udp_announce_is_sent() -> R {
    use crate::net::udp_mux::UdpTx;
    let (mut actor, _tmp, _, hash) = seeded("epoch-udp")?;
    actor.network.port = Some(tr_codec::Port::new(51413)?);
    let (tx, mut rx) = UdpTx::channel();
    actor.network.udp.tx = tx;
    let ann = &mut actor.network.discovery.announcer;
    *ann = crate::discovery::announcer::Announcer::new(false);
    ann.register(
        hash,
        &AnnounceList::from_tiers(&[vec!["udp://8.8.8.8:80/announce".into()]]),
        NOW,
    );
    ann.queue_event(hash, AnnounceEvent::Started, NOW);
    let old = ann.tick(NOW).announces.pop().ok_or("old")?;
    ann.abort_udp_in_flight();
    ann.queue_event(hash, AnnounceEvent::Started, NOW);
    let new = ann.tick(NOW).announces.pop().ok_or("new")?;
    actor.dispatch_tracker(TrackerJob::Announce(old, Dispatched::pending()));
    assert!(rx.try_recv().is_err());
    actor.dispatch_tracker(TrackerJob::Announce(new, Dispatched::pending()));
    assert!(rx.try_recv().is_ok());
    Ok(())
}

/// Without a DNS pool `rebind_network` fails before binding, so Busy means "rebind".
#[tokio::test(flavor = "current_thread")]
async fn tcp_toggle_rebinds_and_order_only_change_does_not() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(NOW), "tcp-toggle")?;
    actor.work.dns = None;
    actor.network.port = Some(tr_codec::Port::new(51413)?);
    let raw = |list: &str, proxy: &str| {
        tr_codec::json::parse(format!(r#"{{"bind_address_ipv4":"127.0.0.1","peer_port":51413,"preferred_transports":{list},"proxy_url":"{proxy}"}}"#).as_bytes())
    };
    let (off, on, swapped) = (r#"["utp"]"#, r#"["utp","tcp"]"#, r#"["tcp","utp"]"#);
    for (old, new, proxy, rebinds) in [
        (off, on, "", true),
        (on, off, "", true),
        (off, on, "socks5://127.0.0.1:1080", true),
        (on, swapped, "", false),
        (on, r#"["tcp"]"#, "", false),
    ] {
        for rebind in [false, true] {
            actor.inbox.config.raw_settings = raw(old, "")?;
            let change = crate::session::settings::SettingsChange {
                raw: raw(new, proxy)?,
                rebind,
                network_flags_changed: false,
            };
            let result = actor.apply_settings(change).await;
            let busy = matches!(&result, Err(EngineError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock);
            assert!(
                if rebinds { busy } else { result.is_ok() },
                "{old} -> {new} {proxy} {rebind}"
            );
            let committed = if rebinds { old } else { new };
            assert_eq!(actor.session_view().tcp_enabled, committed != off);
        }
    }
    Ok(())
}

#[test]
fn live_port_is_pinned_only_for_an_unchanged_setting() -> R {
    let raw = |port: u16| tr_codec::json::parse(format!(r#"{{"peer_port":{port}}}"#).as_bytes());
    let live = Some(tr_codec::Port::new(50000)?);
    for (old, new, live, want) in [(0, 0, live, 50000), (0, 6881, live, 6881), (0, 0, None, 0)] {
        let mut next = raw(new)?;
        settings::keep_live_port(&mut next, &raw(old)?, live);
        assert_eq!(next, raw(want)?, "{old} -> {new}");
    }
    Ok(())
}

/// Needs loopback binds: TCP off drops the UDP socket too if port 0 reaches the bind.
#[tokio::test(flavor = "current_thread")]
async fn tcp_toggle_keeps_the_ephemeral_port() -> R {
    let (mut actor, _tmp) = make_actor(&ManualClock::new(NOW), "tcp-port0")?;
    let mut live = None;
    for list in [r#"["utp","tcp"]"#, r#"["utp"]"#, r#"["utp","tcp"]"#] {
        let text = format!(
            r#"{{"bind_address_ipv4":"127.0.0.1","dht_enabled":false,"peer_port":0,"preferred_transports":{list}}}"#
        );
        let change = settings::SettingsChange {
            raw: tr_codec::json::parse(text.as_bytes())?,
            rebind: false,
            network_flags_changed: false,
        };
        actor.apply_settings(change).await?;
        let port = actor.network.port.ok_or("unbound")?;
        assert_eq!(*live.get_or_insert(port), port, "{list}");
        let settings = &actor.inbox.config.raw_settings;
        assert_eq!(settings.get("peer_port").and_then(Value::as_u64), Some(0));
    }
    tokio::join!(
        actor.network.sockets.shutdown(),
        actor.network.tasks.shutdown()
    );
    Ok(())
}
