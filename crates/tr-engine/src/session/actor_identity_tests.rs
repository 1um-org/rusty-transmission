use std::path::Path;

use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};
use tr_codec::{InfoHash, PeerId, Port};

use super::test_boot::boot_at;
use crate::discovery::announcer::{
    AnnounceEvent, AnnounceUpdate, DueAnnounce, TrackerCounts, TrackerFailure,
};
use crate::discovery::tracker_http::AnnounceRequest;
use crate::seams::{ManualClock, RngMode};
use crate::session::actor::SessionActor;
use crate::session::actor::actor_metadata::{
    MetadataDiskDone, MetadataInstallDone, MetadataKey, MetadataResult,
};
use crate::session::on_peer::PeerBook;
use crate::torrent::magnet_dl::MagnetDownload;
use crate::torrent::{TorrentId, TorrentState};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const PRIVATE: u8 = 7;
const PUBLIC: u8 = 9;

struct Root(std::path::PathBuf);

impl Root {
    fn new(tag: &str) -> Self {
        Self(crate::seams::temp_root::unique_temp_root(&format!(
            "tr-id-{tag}"
        )))
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn trackers() -> AnnounceList {
    AnnounceList::from_tiers(&[vec!["http://tracker.test/announce".into()]])
}

fn boot(
    root: &Path,
    clock: &ManualClock,
    seed: u64,
) -> Result<SessionActor, Box<dyn std::error::Error>> {
    let mut actor = boot_at(root, clock, seed)?;
    actor.network.port = Some(Port::new(51_413)?);
    // A paused-torrent scrape is due at once and would hold back the first announce.
    let now = actor.inbox.seams.clock.now_unix();
    actor
        .network
        .discovery
        .announcer
        .set_scrape_paused(false, now);
    Ok(actor)
}

/// Adds a running torrent: a magnet when `private` is `None`.
fn add(
    a: &mut SessionActor,
    tag: u8,
    private: Option<bool>,
) -> Result<TorrentId, Box<dyn std::error::Error>> {
    let hash = InfoHash::from_bytes([tag; 20]);
    let meta = private.map(|private| {
        let mut meta = PeerBook::sample_meta(tag, private);
        meta.announce_list = trackers();
        meta
    });
    if meta.is_none() {
        let magnet = MagnetMetainfo {
            info_hash: Some(hash),
            announce_list: trackers(),
            ..Default::default()
        };
        a.inbox.state.magnets.insert(hash, magnet);
    }
    let params = PeerBook::add_params(hash, meta, "/dl", 1000);
    let id = a.inbox.state.torrents.add(params)?;
    let entry = a.inbox.state.torrents.torrents.get_mut(&id);
    entry.ok_or("torrent")?.torrent.state = TorrentState::Running;
    Ok(id)
}

fn due(a: &mut SessionActor) -> Vec<DueAnnounce> {
    let now = a.inbox.seams.clock.now_unix();
    a.network.discovery.announcer.tick(now).announces
}

fn finish(a: &mut SessionActor, due: &DueAnnounce, failure: Option<&str>) -> bool {
    let now = a.inbox.seams.clock.now_unix();
    let result = match failure {
        Some(message) => Err(TrackerFailure {
            message,
            retry_after: 0,
        }),
        // Full counts, so no scrape falls due ahead of the next announce.
        None => Ok(AnnounceUpdate {
            counts: TrackerCounts {
                seeders: Some(1),
                leechers: Some(1),
                downloads: Some(1),
                downloaders: None,
            },
            ..Default::default()
        }),
    };
    let mut rng = RngMode::Seeded(1);
    let ann = &mut a.network.discovery.announcer;
    ann.finish_announce(due, result, now, &mut rng)
}

fn sent(a: &mut SessionActor, due: &DueAnnounce) -> Result<(PeerId, u32), crate::EngineError> {
    let AnnounceRequest { peer_id, key, .. } = a.announce_request(due)?;
    Ok((PeerId(peer_id), key))
}

fn shaken(a: &mut SessionActor, tag: u8) -> Result<PeerId, Box<dyn std::error::Error>> {
    let hash = InfoHash::from_bytes([tag; 20]);
    let mut torrents = a.handshake_torrents().into_iter();
    let found = torrents.find(|t| t.info_hash == hash);
    Ok(found.ok_or("torrent is not accepting handshakes")?.peer_id)
}

/// The private and public announced identities, each checked against its handshake.
fn identities(a: &mut SessionActor) -> Result<[(PeerId, u32); 2], Box<dyn std::error::Error>> {
    a.register_torrents();
    let (mut private, mut public) = (None, None);
    for announce in due(a) {
        let tag = announce.tier.info_hash.as_bytes()[0];
        let identity = sent(a, &announce)?;
        assert_eq!(shaken(a, tag)?, identity.0);
        *(if tag == PUBLIC {
            &mut public
        } else {
            &mut private
        }) = Some(identity);
    }
    Ok([private.ok_or("private")?, public.ok_or("public")?])
}

fn boot_both(root: &Path, seed: u64) -> Result<SessionActor, Box<dyn std::error::Error>> {
    let mut a = boot(root, &ManualClock::new(1_000_000), seed)?;
    add(&mut a, PRIVATE, Some(true))?;
    add(&mut a, PUBLIC, Some(false))?;
    Ok(a)
}

#[tokio::test(flavor = "current_thread")]
async fn only_private_identity_survives_a_restart() -> TestResult {
    let root = Root::new("restart");
    let mut a = boot_both(&root.0, 7)?;
    let [private, public] = identities(&mut a)?;
    assert!(private.0.is_valid_mod36());
    assert!(private.0.as_bytes().starts_with(&PeerId::TR4140_PREFIX));
    assert_eq!(public, (a.network.peer_id, a.network.tracker_key));
    assert_ne!(private, public);
    let other = a.identity.of(InfoHash::from_bytes([8; 20]));
    assert!(other.0 != private.0 && other.1 != private.1);
    drop(a);

    let mut b = boot_both(&root.0, 8)?;
    b.network.port = Some(Port::new(40_000)?);
    let [private_again, public_again] = identities(&mut b)?;
    assert_eq!(private_again, private);
    assert_ne!(public_again, public);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn unusable_secret_still_boots_with_a_per_run_identity() -> TestResult {
    let root = Root::new("unusable");
    std::fs::create_dir_all(root.0.join("config").join("peer-identity"))?;
    let mut a = boot_both(&root.0, 7)?;
    let [private, public] = identities(&mut a)?;
    assert_ne!(private, public);
    drop(a);
    let mut b = boot_both(&root.0, 7)?;
    assert_ne!(identities(&mut b)?[0], private);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn rejected_started_is_retried_unchanged() -> TestResult {
    let root = Root::new("rejected");
    let clock = ManualClock::new(1_000_000);
    let mut a = boot(&root.0, &clock, 7)?;
    add(&mut a, PRIVATE, Some(true))?;
    a.register_torrents();
    let mut announce = due(&mut a).pop().ok_or("started")?;
    let identity = sent(&mut a, &announce)?;
    // Each step is longer than a tracker's refusal window for a repeated `started`.
    for _ in 0..4 {
        assert!(finish(&mut a, &announce, Some("Rate limit exceeded")));
        assert!(due(&mut a).is_empty(), "no immediate retry");
        clock.advance(std::time::Duration::from_secs(3_700));
        announce = due(&mut a).pop().ok_or("retry")?;
        assert_eq!(announce.event, AnnounceEvent::Started);
        assert_eq!(sent(&mut a, &announce)?, identity);
    }
    assert!(finish(&mut a, &announce, None));
    assert!(due(&mut a).is_empty());
    Ok(())
}

fn install_private(a: &mut SessionActor, id: TorrentId) -> TestResult {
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
    meta.announce_list = trackers();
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
    for stopped_failure in [None, Some("unreachable")] {
        let root = Root::new("magnet");
        let mut a = boot(&root.0, &ManualClock::new(1_000_000), 7)?;
        let id = add(&mut a, PRIVATE, None)?;
        a.register_torrents();
        let started = due(&mut a).pop().ok_or("magnet started")?;
        let magnet = sent(&mut a, &started)?;
        assert_eq!(magnet, (a.network.peer_id, a.network.tracker_key));
        assert_eq!(shaken(&mut a, PRIVATE)?, magnet.0);
        assert!(finish(&mut a, &started, None));

        install_private(&mut a, id)?;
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
