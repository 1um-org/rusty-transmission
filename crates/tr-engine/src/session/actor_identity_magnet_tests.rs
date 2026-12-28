//! A magnet that turns out to be private gives up its per-run identity.

use tr_codec::InfoHash;
use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};

use super::*;
use crate::session::actor::actor_discovery::{Dispatched, TrackerJob};
use crate::session::actor::actor_metadata::{
    MetadataDiskDone, MetadataInstallDone, MetadataKey, MetadataResult,
};
use crate::torrent::magnet_dl::MagnetDownload;

fn install_private(a: &mut SessionActor, id: TorrentId, list: AnnounceList) -> TestResult {
    let hash = InfoHash::from_bytes([PRIVATE; 20]);
    let entry = a.inbox.state.torrents.torrents.get(&id).ok_or("torrent")?;
    let key = MetadataKey {
        peer: None,
        torrent: id,
        hash,
        generation: entry.torrent.verify_generation,
        size: 1024,
    };
    let mut meta = PeerBook::sample_meta(PRIVATE, true);
    meta.announce_list = list;
    let magnet = MagnetMetainfo {
        info_hash: Some(hash),
        ..Default::default()
    };
    let result = Ok(MetadataResult {
        download: MagnetDownload::new(magnet, 1024)?,
        metainfo: Ok(meta),
    });
    let done = MetadataInstallDone { key, result };
    a.finish_metadata(MetadataDiskDone::Install(Box::new(done)));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn magnet_turning_private_stops_the_old_identity_first() -> TestResult {
    for stopped_failure in [None, Some(TrackerErrorKind::ConnectionFailed)] {
        let root = Root::new("magnet");
        let mut a = boot(&root.0, &ManualClock::new(1_000_000), 7)?;
        let id = add(&mut a, PRIVATE, None)?;
        a.register_torrents();
        let started = due(&mut a).pop().ok_or("magnet started")?;
        let magnet = sent(&mut a, &started)?;
        assert_eq!(magnet, (a.network.peer_id, a.network.tracker_key));
        assert_eq!(shaken(&mut a, PRIVATE)?, magnet.0);
        assert!(finish(&mut a, &started, None));

        install_private(&mut a, id, trackers())?;
        // Handshakes are refused while the new files are verified.
        let entry = a.inbox.state.torrents.torrents.get_mut(&id);
        entry.ok_or("torrent")?.torrent.state = TorrentState::Running;
        let stopped = due(&mut a).pop().ok_or("stopped")?;
        assert_eq!(stopped.event, AnnounceEvent::Stopped);
        assert_eq!(sent(&mut a, &stopped)?, magnet);
        assert!(finish(&mut a, &stopped, stopped_failure));

        let started = due(&mut a).pop().ok_or("private started")?;
        assert_eq!(started.event, AnnounceEvent::Started);
        let private = sent(&mut a, &started)?;
        assert_ne!(private.0, magnet.0);
        assert_eq!(private, a.identity.of(started.tier.info_hash));
        assert_eq!(shaken(&mut a, PRIVATE)?, private.0);
    }
    Ok(())
}

/// A UDP Connect still pending at promotion must never be followed by the old identity.
#[tokio::test(flavor = "current_thread")]
async fn promotion_cancels_an_announce_still_connecting() -> TestResult {
    let root = Root::new("connecting");
    let mut a = boot(&root.0, &ManualClock::new(1_000_000), 7)?;
    let id = add(&mut a, PRIVATE, None)?;
    a.register_torrents();
    let (tx, mut rx) = crate::net::udp_mux::UdpTx::channel();
    a.network.udp.tx = tx;
    let list = one_tier(&["udp://8.8.8.8:80/announce"]);
    let hash = InfoHash::from_bytes([PRIVATE; 20]);
    let now = a.inbox.seams.clock.now_unix();
    let ann = &mut a.network.discovery.announcer;
    *ann = crate::discovery::announcer::Announcer::new(false);
    ann.register(hash, &list, now);
    ann.queue_event(hash, AnnounceEvent::Started, now);
    let old = due(&mut a).pop().ok_or("magnet started")?;
    a.dispatch_tracker(TrackerJob::Announce(old, Dispatched::pending()));
    let connect = rx.try_recv()?.payload;

    install_private(&mut a, id, list)?;
    let mut reply = vec![0u8; 4];
    reply.extend_from_slice(connect.get(12..16).ok_or("tid")?);
    reply.extend_from_slice(&[1; 8]);
    let udp = &mut a.network.discovery.udp_tracker;
    let source = "8.8.8.8:80".parse()?;
    udp.receive(&a.network.udp.tx, source, &reply, std::time::Instant::now());
    assert!(rx.try_recv().is_err(), "the superseded Started was sent");
    Ok(())
}

const A: &str = "http://a.tracker.test/announce";
const B: &str = "http://b.tracker.test/announce";

fn one_tier(urls: &[&str]) -> AnnounceList {
    AnnounceList::from_tiers(&[urls.iter().map(|url| (*url).to_owned()).collect()])
}

/// Tracker A fails and B accepts the magnet: B holds the row, so B must get the `stopped`.
#[tokio::test(flavor = "current_thread")]
async fn stopped_follows_the_magnet_to_the_failover_tracker() -> TestResult {
    // The private metadata may keep B in the list, or drop it.
    for private_list in [one_tier(&[A, B]), one_tier(&[A])] {
        let root = Root::new("failover");
        let mut a = boot(&root.0, &ManualClock::new(1_000_000), 7)?;
        let id = add(&mut a, PRIVATE, None)?;
        let now = a.inbox.seams.clock.now_unix();
        let hash = InfoHash::from_bytes([PRIVATE; 20]);
        let ann = &mut a.network.discovery.announcer;
        ann.register(hash, &one_tier(&[A, B]), now);
        ann.queue_event(hash, AnnounceEvent::Started, now);

        let first = due(&mut a).pop().ok_or("to A")?;
        assert_eq!(first.url, A);
        assert!(finish(
            &mut a,
            &first,
            Some(TrackerErrorKind::ConnectionFailed)
        ));
        let second = due(&mut a).pop().ok_or("to B")?;
        assert_eq!(second.url, B);
        let magnet = sent(&mut a, &second)?;
        assert!(finish(&mut a, &second, None));

        install_private(&mut a, id, private_list)?;
        let stopped = due(&mut a).pop().ok_or("stopped")?;
        assert_eq!(stopped.event, AnnounceEvent::Stopped);
        assert_eq!(stopped.url, B);
        assert_eq!(sent(&mut a, &stopped)?, magnet);
        assert!(finish(&mut a, &stopped, None));

        let started = due(&mut a).pop().ok_or("private started")?;
        assert_eq!(started.event, AnnounceEvent::Started);
        assert_eq!(started.url, A);
        assert_ne!(sent(&mut a, &started)?.0, magnet.0);
    }
    Ok(())
}
