#![forbid(unsafe_code)]

mod common;

use std::error::Error;

use base64::Engine;
use tr_codec::crypto::Xoshiro256;
use tr_codec::metainfo::parse_magnet;

use common::fixture;

#[test]
fn upstream_magnet_hash_forms_and_query_parameters() -> Result<(), Box<dyn Error>> {
    let hex = "d2354010a3ca4ade5b7427bb093a62a3899ff381";
    let base32 = "2I2UAEFDZJFN4W3UE65QSOTCUOEZ744B";
    let name = "dn=Display%20Name";
    let first = "tr=http%3A%2F%2Ftracker.openbittorrent.com%2Fannounce";
    let second = "tr=http%3A%2F%2Ftracker.opentracker.org%2Fannounce";
    let webseed = "ws=http%3A%2F%2Fserver.webseed.org%2Fpath%2Fto%2Ffile";
    let canonical = format!("magnet:?xt=urn:btih:{hex}&{name}&{first}&{second}&{webseed}");
    for uri in [
        canonical.clone(),
        format!("magnet:?xt=urn:btih:{hex}&empty&{name}&{first}&{second}&{webseed}"),
        format!(
            "magnet:?xt=urn:btih:{hex}&empty&empty_again&{name}&{first}&empty_again&=&{webseed}&{second}"
        ),
        format!("magnet:?xt=urn:btih:{base32}&{name}&{first}&{webseed}&{second}"),
    ] {
        let parsed = parse_magnet(&uri)?;
        assert_eq!(
            parsed.info_hash.map(|hash| hash.to_hex()).as_deref(),
            Some(hex)
        );
        assert_eq!(parsed.name, "Display Name");
        assert_eq!(parsed.webseeds, ["http://server.webseed.org/path/to/file"]);
        assert_eq!(parsed.to_magnet().as_deref(), Some(canonical.as_str()));
        let trackers: Vec<_> = parsed
            .announce_list
            .entries()
            .iter()
            .map(|entry| (entry.tier, entry.announce.as_str(), entry.scrape.as_deref()))
            .collect();
        assert_eq!(
            trackers,
            [
                (
                    0,
                    "http://tracker.openbittorrent.com/announce",
                    Some("http://tracker.openbittorrent.com/scrape")
                ),
                (
                    1,
                    "http://tracker.opentracker.org/announce",
                    Some("http://tracker.opentracker.org/scrape")
                ),
            ]
        );
    }
    for raw in [hex, base32] {
        let parsed = parse_magnet(raw)?;
        assert_eq!(
            parsed.info_hash.map(|hash| hash.to_hex()).as_deref(),
            Some(hex)
        );
        assert!(parsed.announce_list.is_empty());
        assert!(parsed.webseeds.is_empty());
    }
    Ok(())
}

#[test]
fn archlinux_fixture_roundtrips() -> Result<(), Box<dyn Error>> {
    let bytes = fixture("libtransmission/archlinux-2025.05.01-x86_64.iso.magnet")?;
    let uri = std::str::from_utf8(bytes)?.trim_ascii();
    let metainfo = parse_magnet(uri)?;
    assert_eq!(metainfo.name, "archlinux-2025.05.01-x86_64.iso");
    assert_eq!(
        metainfo.info_hash.map(|hash| hash.to_hex()).as_deref(),
        Some("2e34989b1c60df821b2d046c884d8f4d1858b97a")
    );
    assert_eq!(metainfo.to_magnet().as_deref(), Some(uri));
    Ok(())
}

#[test]
fn upstream_magnet_fuzz_regression_and_seeded_bytes() -> Result<(), Box<dyn Error>> {
    let decoded = base64::engine::general_purpose::STANDARD
        .decode("UICOl7RLjChs/QZZwNH4sSQwuH890UMHuoxoWBmMkr0=")?;
    assert!(parse_magnet(&String::from_utf8_lossy(&decoded)).is_err());

    let mut rng = Xoshiro256::from_seed(0x9e37_79b9_0002);
    let mut bytes = [0; 1024];
    for _ in 0..2_000 {
        let len = (rng.next_u64() % 1024) as usize;
        let sample = bytes.get_mut(..len).ok_or("fuzz sample length")?;
        rng.fill_bytes(sample);
        assert!(parse_magnet(&String::from_utf8_lossy(sample)).is_err());
    }
    Ok(())
}
