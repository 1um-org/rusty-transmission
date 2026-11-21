// RS-12 (B94, D-10010..D-10019) tests for the dht/udp/lpd/ip_cache leftovers. Not translated from upstream; no line format, no ledger row.
use crate::ip_cache::global_source_ip_helpers::get_source_address;
use crate::net::*;
use crate::tr_dht::*;
use crate::tr_lpd::*;
use crate::transmission::*;

// the bootstrap-file port word: libstdc++ unsigned extraction (sign, digit prefix; overflow and no digits are None)
#[test]
fn rs12_parse_port_reads_a_port_as_libstdcxx_does() {
    assert_eq!(parse_port(b"6881"), Some(6881));
    assert_eq!(parse_port(b"0"), Some(0));
    assert_eq!(parse_port(b"65535"), Some(65535));
    assert_eq!(parse_port(b"+80"), Some(80));
    assert_eq!(parse_port(b"12ab"), Some(12));
    assert_eq!(parse_port(b"-1"), Some(65535));
    assert_eq!(parse_port(b"-0"), Some(0));
    assert_eq!(parse_port(b"65536"), None);
    assert_eq!(parse_port(b"99999999999"), None);
    assert_eq!(parse_port(b"abc"), None);
    assert_eq!(parse_port(b""), None);
    assert_eq!(parse_port(b"-"), None);
}

// the swarm status enum keeps the order and the u8 values of the C++ enum class
#[test]
fn rs12_swarm_status_enum_order_and_values() {
    use tr_dht_impl__SwarmStatus as S;
    let all = [S::Stopped, S::Broken, S::Poor, S::Firewalled, S::Good];
    for (i, s) in all.iter().enumerate() {
        assert_eq!(*s as u8 as usize, i);
    }
    assert!(all.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(S::default(), S::Stopped);
}

// the TorrentComparator of tr_lpd (activity, then announce_after, then equal) is the key (activity, announce_after)
#[test]
fn rs12_lpd_sort_key_matches_the_c_comparator() {
    let mk = |a: u8, t: i64| tr_lpd__Mediator__TorrentInfo {
        info_hash_str: [b'0' + a; 40],
        activity: tr_torrent_activity(a as _),
        allows_lpd: true,
        announce_after: t,
    };
    let mut v = Vec::new();
    for a in 0..3u8 {
        for t in [5i64, 1, 3, 1] {
            v.push(mk(a, t));
        }
    }
    v.reverse();
    let mut by_cmp = v.clone();
    let cmp = |a: &tr_lpd__Mediator__TorrentInfo, b: &tr_lpd__Mediator__TorrentInfo| -> bool {
        if a.activity != b.activity {
            return a.activity < b.activity;
        }
        if a.announce_after != b.announce_after {
            return a.announce_after < b.announce_after;
        }
        false
    };
    by_cmp.sort_by(|a, b| {
        if cmp(a, b) {
            std::cmp::Ordering::Less
        } else if cmp(b, a) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    });
    v.sort_unstable_by_key(|t| (t.activity, t.announce_after));
    let keys = |x: &Vec<tr_lpd__Mediator__TorrentInfo>| {
        x.iter()
            .map(|t| (t.activity.0 as i64, t.announce_after))
            .collect::<Vec<_>>()
    };
    assert_eq!(keys(&v), keys(&by_cmp));
}

// ip_cache get_source_address on std sockets: a connected UDP probe to a loopback destination answers with the loopback address
#[test]
fn rs12_get_source_address_loopback_v4() {
    let lo = tr_address::from_v4_octets([127, 0, 0, 1]);
    let mut err = 0;
    let got = get_source_address(&lo, tr_port::from_host(6969), &lo, &mut err);
    assert_eq!(got.and_then(|a| a.v4_octets()), Some([127, 0, 0, 1]));
    assert_eq!(err, 0);
}

// a bind address this host does not own fails like bind() did: None and the OS error code in err_out
#[test]
fn rs12_get_source_address_unowned_bind_reports_the_os_error() {
    let dst = tr_address::from_v4_octets([127, 0, 0, 1]);
    let bind = tr_address::from_v4_octets([203, 0, 113, 77]);
    let mut err = 0;
    let got = get_source_address(&dst, tr_port::from_host(6969), &bind, &mut err);
    assert!(got.is_none());
    assert_eq!(err, libc::EADDRNOTAVAIL);
}
