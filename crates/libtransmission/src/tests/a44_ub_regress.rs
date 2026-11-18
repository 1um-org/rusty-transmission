// A44 stress tests for two upstream data races that the port fixed without a regression test (not translated from upstream; no ledger row).
// Both races are gone by construction in safe Rust (an AtomicU32, an openssl::init Once), so neither test can fail before a "fix": they pin the
// property the race would break (unique ids, correct digests) under several threads, and give Miri/TSan a concurrent path to check.
use crate::announce_list::*;
use crate::crypto_utils::*;
use crate::crypto_utils_openssl::*;
use crate::transmission::tr_tracker_id_t;
use crate::*;

// UB-announce_list-001: tr_announce_list::next_unique_id() is a read-modify-write on a function-local static upstream. Several threads that build
// announce lists at once must still hand out one id per tracker, across all lists.
#[test]
fn a44_ub_announce_list_001_concurrent_lists_get_unique_tracker_ids() {
    let (threads, per_thread) = if cfg!(miri) {
        (3usize, 6usize)
    } else {
        (8, 200)
    };
    let ids: Vec<Vec<tr_tracker_id_t>> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let mut list = tr_announce_list::new();
                    for i in 0..per_thread {
                        let url = format!("https://a44-tracker-{t}-{i}.example.com/announce");
                        assert!(list.add(url.as_bytes()), "add {url}");
                    }
                    assert_eq!(list.size(), per_thread);
                    list.iter().map(|tr| tr.id).collect::<Vec<_>>()
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut all: Vec<tr_tracker_id_t> = ids.into_iter().flatten().collect();
    assert_eq!(all.len(), threads * per_thread);
    all.sort_unstable();
    all.dedup();
    assert_eq!(
        all.len(),
        threads * per_thread,
        "two trackers got the same unique id"
    );
}

// UB-crypto_utils_openssl-001: log_openssl_error (private, runs only after a failing OpenSSL call, which no test can induce) did an unsynchronised
// check-and-set of `strings_loaded` upstream. The port replaced it with openssl::init (a std::sync::Once). This test hammers the public openssl
// paths (SHA-1, SHA-256, RAND_bytes; the first call of each initialises the library) from several threads at once and checks every result.
#[test]
fn a44_ub_crypto_utils_openssl_001_concurrent_first_use_is_correct() {
    let (threads, rounds) = if cfg!(miri) {
        (3usize, 2usize)
    } else {
        (8, 200)
    };
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(move || {
                    for _ in 0..rounds {
                        let h1 = tr_sha1::digest((sv!("test"),));
                        assert_eq!(
                            tr_sha1_to_string(&h1).operator_string_view(),
                            sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3")
                        );
                        let h2 = tr_sha256::digest((sv!("test"),));
                        assert_eq!(
                            tr_sha256_to_string(&h2).operator_string_view(),
                            sv!("9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08")
                        );
                        let mut buf = [0u8; 64];
                        assert!(tr_rand_buffer_crypto_slice(&mut buf));
                    }
                })
            })
            .collect();
        for h in hs {
            h.join().unwrap();
        }
    });
}
