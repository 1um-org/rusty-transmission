use std::path::Path;

use tr_codec::metainfo::{AnnounceList, MagnetMetainfo};
use tr_codec::{InfoHash, PeerId, Port};

use super::PeerIdentity;
use super::test_boot::boot_at;
use crate::discovery::TrackerErrorKind;
use crate::discovery::announcer::{
    AnnounceEvent, AnnounceUpdate, DueAnnounce, TrackerCounts, TrackerFailure,
};
use crate::discovery::tracker_http::AnnounceRequest;
use crate::disk::ConfinedDir;
use crate::seams::{ManualClock, PrivacyProfile, RngMode};
use crate::session::actor::SessionActor;
use crate::session::on_peer::PeerBook;
use crate::torrent::{TorrentId, TorrentState};

#[path = "actor_identity_magnet_tests.rs"]
mod magnet;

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

fn finish(a: &mut SessionActor, due: &DueAnnounce, failure: Option<TrackerErrorKind>) -> bool {
    let now = a.inbox.seams.clock.now_unix();
    let result = match failure {
        Some(kind) => Err(TrackerFailure { kind }),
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
    for tag in [PRIVATE, PUBLIC] {
        let hash = InfoHash::from_bytes([tag; 20]);
        a.network.discovery.announcer.upload(hash, 500);
    }
    assert!(private.0.is_valid_mod36());
    assert!(private.0.as_bytes().starts_with(&PeerId::TR4140_PREFIX));
    assert_eq!(public, (a.network.peer_id, a.network.tracker_key));
    assert_ne!(private, public);
    let other = a.identity.of(InfoHash::from_bytes([8; 20]));
    assert!(other.0 != private.0 && other.1 != private.1);
    drop(a);

    let mut b = boot_both(&root.0, 8)?;
    b.network.port = Some(Port::new(40_000)?);
    b.register_torrents();
    let announces = due(&mut b);
    assert_eq!(announces.len(), 2);
    for announce in announces {
        let again = sent(&mut b, &announce)?;
        if announce.tier.info_hash == InfoHash::from_bytes([PRIVATE; 20]) {
            assert_eq!(again, private);
        } else {
            assert_ne!(again, public);
        }
        // The new port is announced, and the tracker counters start over.
        let wire = b.announce_request(&announce)?;
        assert_eq!(wire.port, 40_000);
        assert_eq!((wire.uploaded, wire.downloaded), (0, 0));
        assert_eq!(wire.event, AnnounceEvent::Started);
    }
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn rebind_keeps_the_identity_without_writing_the_secret() -> TestResult {
    let root = Root::new("rebind");
    let mut a = boot_both(&root.0, 7)?;
    let before = identities(&mut a)?;
    let secret = root.0.join("config").join("peer-identity");
    // A rebind that read or wrote the file again would recreate it.
    std::fs::remove_file(&secret)?;
    let mut raw = a.inbox.config.raw_settings.clone();
    let map = raw.as_object_mut().ok_or("settings")?;
    map.insert("peer_port".into(), 0_u64.into());
    a.rebind_network(raw).await?;
    for (tag, identity) in [PRIVATE, PUBLIC].into_iter().zip(before) {
        let hash = InfoHash::from_bytes([tag; 20]);
        assert_eq!(a.identity_of(hash), identity);
    }
    assert!(!secret.exists());
    a.network.sockets.shutdown().await;
    a.network.tasks.shutdown().await;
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
async fn unwritable_config_folder_falls_back_to_a_per_run_secret() -> TestResult {
    use std::os::unix::fs::PermissionsExt;
    let root = Root::new("readonly");
    std::fs::create_dir_all(&root.0)?;
    let dir = ConfinedDir::open_root(&root.0, PrivacyProfile::UpstreamCompat)?;
    let chmod = |mode| std::fs::set_permissions(&root.0, std::fs::Permissions::from_mode(mode));
    chmod(0o500)?;
    // Root ignores the mode, so there is no write failure to observe.
    if std::fs::write(root.0.join("probe"), b"").is_ok() {
        return Ok(());
    }
    let hash = InfoHash::from_bytes([PRIVATE; 20]);
    let first = PeerIdentity::load(&dir)?.of(hash);
    let second = PeerIdentity::load(&dir)?.of(hash);
    chmod(0o700)?;
    assert_ne!(first, second);
    assert!(!root.0.join("peer-identity").exists());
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
        assert!(finish(
            &mut a,
            &announce,
            Some(TrackerErrorKind::TrackerRejected)
        ));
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
