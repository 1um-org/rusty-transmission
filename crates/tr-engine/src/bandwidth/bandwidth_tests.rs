#[path = "bandwidth_schedule_tests.rs"]
mod schedule;

use crate::seams::RngMode;

use super::{
    BANDWIDTH_PERIOD_MS, BandwidthScope, BandwidthTree, Direction, GroupError, GroupUpdate, Limits,
    ParentLimits, PeerBandwidth, PeerKey, Priority, Rates, TorrentBandwidth, TorrentKey,
};

const DOWN: Direction = Direction::Download;
const UP: Direction = Direction::Upload;

#[test]
fn named_groups_preserve_creation_order_and_validate_partial_updates() -> Result<(), GroupError> {
    let mut tree = BandwidthTree::default();
    tree.update_group(
        " zeta ",
        GroupUpdate {
            download_limit: Some(77),
            ..Default::default()
        },
    )?;
    tree.update_group("alpha", GroupUpdate::default())?;
    assert_eq!(
        tree.update_group(" ", GroupUpdate::default()),
        Err(GroupError::EmptyName)
    );
    assert_eq!(
        tree.update_group(
            "zeta",
            GroupUpdate {
                download_limit: Some(-1),
                upload_limit: Some(10),
                ..Default::default()
            }
        ),
        Err(GroupError::NegativeLimit)
    );
    assert_eq!(
        tree.update_group(
            "invalid",
            GroupUpdate {
                upload_limit: Some(-2),
                ..Default::default()
            }
        ),
        Err(GroupError::NegativeLimit)
    );
    assert_eq!(
        tree.groups()
            .iter()
            .map(|group| group.name())
            .collect::<Vec<_>>(),
        ["zeta", "alpha"]
    );
    assert_eq!(
        tree.group("zeta")
            .map(|group| group.settings().upload_limit),
        Some(0)
    );
    assert_eq!(
        tree.group("zeta").map(|group| group.limit(DOWN)),
        Some(None)
    );
    tree.update_group(
        "zeta",
        GroupUpdate {
            download_limited: Some(true),
            ..Default::default()
        },
    )?;
    assert_eq!(
        tree.group("zeta").and_then(|group| group.limit(DOWN)),
        Some(77_000)
    );
    Ok(())
}

#[test]
fn group_state_restores_integer_and_float_limits() -> Result<(), GroupError> {
    let mut tree = BandwidthTree::default();
    tree.decode_groups(br#"{"b":{"download_limit":77.0,"download_limited":true,"upload_limit":9,"upload_limited":true}}"#)?;
    assert!(tree.set_group_parent_limits(
        "b",
        ParentLimits {
            download: true,
            upload: false
        }
    ));
    assert!(
        tree.group("b")
            .is_some_and(|group| group.honors_session_limits(DOWN))
    );
    assert_eq!(
        tree.group("b").and_then(|group| group.limit(DOWN)),
        Some(77_000)
    );
    assert_eq!(
        tree.group("b").and_then(|group| group.limit(UP)),
        Some(9_000)
    );
    let encoded = tree.encode_groups()?;
    assert_eq!(
        tree.decode_groups(br#"{"a":{"download_limit":10},"c":{"upload_limit":-2}}"#),
        Err(GroupError::NegativeLimit)
    );
    assert_eq!(tree.encode_groups()?, encoded);
    let mut restored = BandwidthTree::default();
    restored.decode_groups(encoded.as_bytes())?;
    assert_eq!(
        restored
            .group("b")
            .map(|group| group.settings().honors_session_limits),
        Some(false)
    );
    Ok(())
}

#[test]
fn pulse_clamps_shared_budgets_and_tracks_raw_and_piece_rates() -> Result<(), GroupError> {
    let mut tree = BandwidthTree {
        session: Limits {
            download: Some(4_000),
            upload: None,
        },
        ..Default::default()
    };
    let torrent = TorrentKey(1);
    let a = PeerKey(1);
    let b = PeerKey(2);
    tree.put_torrent(
        torrent,
        TorrentBandwidth {
            group: Some("live".into()),
            limits: Limits {
                download: Some(3_000),
                upload: None,
            },
            ..Default::default()
        },
    );
    tree.update_group(
        "live",
        GroupUpdate {
            download_limit: Some(2),
            download_limited: Some(true),
            ..Default::default()
        },
    )?;
    assert!(tree.set_peer_torrent(a, torrent));
    assert!(tree.set_peer_torrent(b, torrent));
    let mut rng = RngMode::Seeded(42);
    let grants = tree.grant_pulse(DOWN, BANDWIDTH_PERIOD_MS, &mut rng);
    assert_eq!(grants.len(), 2);
    assert!(grants.iter().all(|grant| grant.bytes == 500));
    tree.refill(DOWN, BANDWIDTH_PERIOD_MS);
    tree.consume(a, DOWN, 750, true, 100);
    assert_eq!(tree.clamp(b, DOWN, 2000), 1_000);
    tree.consume(a, DOWN, 750, false, 100);
    assert_eq!(tree.clamp(b, DOWN, 2000), 250);
    tree.consume(b, DOWN, 250, false, 351);
    assert_eq!(
        tree.rates(BandwidthScope::Group("live"), DOWN, 351),
        Some(Rates {
            raw_bytes_per_second: 500,
            piece_bytes_per_second: 375
        })
    );
    assert_eq!(
        tree.rates(BandwidthScope::Session, DOWN, 2100),
        Some(Rates {
            raw_bytes_per_second: 125,
            piece_bytes_per_second: 0
        })
    );
    assert_eq!(tree.clamp(a, DOWN, 2000), 0);
    assert!(tree.set_torrent_group(torrent, "  "));
    assert_eq!(
        tree.torrent(torrent)
            .and_then(|torrent| torrent.group.as_deref()),
        None
    );
    assert_eq!(tree.clamp(a, DOWN, 2000), 500);
    tree.refill(DOWN, BANDWIDTH_PERIOD_MS);
    assert_eq!(tree.clamp(a, DOWN, 2000), 1500);
    Ok(())
}

#[test]
fn priority_rounds_fall_through_and_seeded_shuffle_is_repeatable() {
    let mut tree = BandwidthTree::default();
    for (id, priority) in [
        (1, Priority::High),
        (2, Priority::Normal),
        (3, Priority::Low),
    ] {
        let torrent = TorrentKey(id);
        tree.put_torrent(torrent, TorrentBandwidth::default());
        assert!(tree.set_torrent_priority(torrent, priority));
        let peer = PeerKey(id);
        assert!(tree.set_peer_torrent(peer, torrent));
        assert!(tree.configure_peer(
            peer,
            PeerBandwidth {
                priority: Priority::High,
                ..Default::default()
            }
        ));
    }
    let grants = tree.grant_pulse(UP, 500, &mut RngMode::Seeded(42));
    assert_eq!(grants, tree.grant_pulse(UP, 500, &mut RngMode::Seeded(42)));
    assert_eq!(
        grants.iter().map(|grant| grant.round).collect::<Vec<_>>(),
        [Priority::High, Priority::Normal, Priority::Low]
    );
    for id in [1, 2, 3] {
        assert_eq!(
            grants
                .iter()
                .filter(|grant| grant.peer == PeerKey(id))
                .count(),
            1
        );
    }
}

#[test]
fn honoring_parent_caps_is_per_direction_and_bypass_still_accounts_upstream() {
    let mut tree = BandwidthTree {
        session: Limits {
            download: Some(1000),
            upload: Some(0),
        },
        ..Default::default()
    };
    let torrent = TorrentKey(1);
    let peer = PeerKey(1);
    tree.put_torrent(torrent, TorrentBandwidth::default());
    assert!(tree.set_peer_torrent(peer, torrent));
    assert!(tree.configure_peer(
        peer,
        PeerBandwidth {
            honors_parent_limits: ParentLimits {
                download: false,
                upload: true
            },
            ..Default::default()
        }
    ));
    tree.refill(DOWN, 500);
    tree.refill(UP, 500);
    assert_eq!(tree.clamp(peer, DOWN, 1000), 1000);
    // Session upload Some(0) = paused (P1-8): a parent-honoring peer gets 0.
    assert_eq!(tree.clamp(peer, UP, 1000), 0);
    tree.consume(peer, DOWN, 500, false, 1);
    assert!(tree.configure_peer(peer, PeerBandwidth::default()));
    assert_eq!(tree.clamp(peer, DOWN, 1000), 0);
    assert_eq!(tree.clamp(peer, UP, 1000), 0);
}

#[test]
fn group_trim_and_prune_keep_referenced_and_non_default_groups() -> Result<(), GroupError> {
    let lim = GroupUpdate {
        download_limit: Some(5),
        download_limited: Some(true),
        ..Default::default()
    };
    let mut tree = BandwidthTree::default();
    tree.update_group("  zeta ", lim)?;
    tree.update_group("zeta", GroupUpdate::default())?;
    assert_eq!(tree.groups().len(), 1);
    assert!(tree.group(" zeta").is_some() && tree.group("zeta  ").is_some());
    assert!(tree.set_group_parent_limits(" zeta\t", ParentLimits::both(false)));
    assert!(
        !tree
            .group("zeta")
            .is_some_and(|g| g.honors_session_limits(UP))
    );
    tree.put_torrent(TorrentKey(1), TorrentBandwidth::default());
    assert!(tree.set_torrent_group(TorrentKey(1), "  zeta"));
    tree.update_group("a", GroupUpdate::default())?;
    tree.update_group("b", lim)?;
    tree.update_group("c", GroupUpdate::default())?;
    let tb = TorrentBandwidth {
        group: Some("c".to_owned()),
        ..Default::default()
    };
    tree.put_torrent(TorrentKey(2), tb);
    tree.prune_unused_groups();
    let names: Vec<&str> = tree.groups().iter().map(|g| g.name()).collect();
    assert_eq!(names, ["zeta", "b", "c"]);
    assert_eq!(
        tree.torrents.get(&TorrentKey(2)).and_then(|n| n.group),
        Some(2)
    );
    assert_eq!(tree.group("c").map(|g| g.name()), Some("c"));
    Ok(())
}
