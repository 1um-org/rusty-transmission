use super::*;
use tr_codec::ip::SocketAddr4;
use tr_codec::wire::pex::PexPeer;

#[test]
fn blocklisted_peers_are_counted_not_returned() -> Result<(), EngineError> {
    let mut blocklist = Blocklist::new(true);
    blocklist.reload(b"bad:1.2.3.0-1.2.3.255\n")?;
    let peer = |ip: [u8; 4]| PexPeer {
        addr: SocketAddr4 { ip, port: 6881 },
        flags: 0,
    };
    let pex = UtPex {
        added: vec![peer([1, 2, 3, 4]), peer([9, 9, 9, 9]), peer([1, 2, 3, 5])],
        ..UtPex::default()
    };
    let (peers, blocked) = extract_pex_peers_counted(&pex, FamilyPolicy::default(), &blocklist);
    assert_eq!((peers.len(), blocked), (1, 2));
    assert_eq!(
        extract_pex_peers(&pex, FamilyPolicy::default(), &blocklist).len(),
        1
    );
    Ok(())
}

#[test]
fn utp_flag_extraction_handles_advertised_and_zero_flags() {
    let blocklist = Blocklist::new(false);
    let peer = |ip: [u8; 4], flags| PexPeer {
        addr: SocketAddr4 { ip, port: 6881 },
        flags,
    };
    let pex = UtPex {
        added: vec![
            peer([9, 9, 9, 1], 0),
            peer([9, 9, 9, 2], PEX_FLAG_IS_REACHABLE),
            peer([9, 9, 9, 3], PEX_FLAG_IS_REACHABLE | PEX_FLAG_SUPPORTS_UTP),
            peer([9, 9, 9, 4], PEX_FLAG_SUPPORTS_UTP),
        ],
        ..UtPex::default()
    };
    let (candidates, blocked) =
        extract_pex_peers_with_utp_counted(&pex, FamilyPolicy::default(), &blocklist);
    assert_eq!(blocked, 0);
    let got: Vec<_> = candidates
        .into_iter()
        .map(|c| (c.addr.socket_addr(), c.supports_utp))
        .collect();
    assert_eq!(
        got,
        vec![
            (SocketAddr::from(([9, 9, 9, 1], 6881)), None),
            (SocketAddr::from(([9, 9, 9, 2], 6881)), Some(false)),
            (SocketAddr::from(([9, 9, 9, 3], 6881)), Some(true)),
            (SocketAddr::from(([9, 9, 9, 4], 6881)), Some(true)),
        ]
    );
}
