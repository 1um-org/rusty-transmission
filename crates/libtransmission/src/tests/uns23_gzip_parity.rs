// UNS-23 tests (not translated from upstream; no line format, no ledger row): the own gzip paths
// (rpc_server::rpc_gzip = flate2 GzEncoder; rpcimpl::blocklist_decompress = flate2 GzDecoder + take(CAP + 1))
// against the C libdeflate kept linked through tr-libdeflate-sys (dev-dependency) as the oracle.
// `c_blocklist_decompress` is the previous implementation (libdeflate loop, BUG-20 cap) kept as the reference.
use crate::rpc_server::rpc_gzip;
use crate::rpcimpl::blocklist_decompress;
use std::io::Write;
use std::os::raw::c_void;
use tr_libdeflate_sys::*;

const CAP: usize = 256 * 1024 * 1024;

fn c_blocklist_decompress(body: &[u8]) -> Result<Vec<u8>, ()> {
    // SAFETY: no preconditions; freed below.
    let d = unsafe { libdeflate_alloc_decompressor() };
    let mut content: Vec<u8> = vec![0; 1024 * 128];
    let r = loop {
        let mut actual: usize = 0;
        // SAFETY: d is live; body and content are valid for their lengths.
        let res = unsafe { libdeflate_gzip_decompress(d, body.as_ptr() as *const c_void, body.len(), content.as_mut_ptr() as *mut c_void, content.len(), &mut actual) };
        match res {
            libdeflate_result::LIBDEFLATE_INSUFFICIENT_SPACE => {
                if content.len() >= CAP {
                    break Err(());
                }
                content.resize(content.len().saturating_mul(2).min(CAP), 0);
            }
            libdeflate_result::LIBDEFLATE_BAD_DATA => break if body.len() > CAP { Err(()) } else { Ok(body.to_vec()) },
            libdeflate_result::LIBDEFLATE_SUCCESS => {
                content.resize(actual, 0);
                break Ok(content);
            }
            _ => break Ok(content),
        }
    };
    // SAFETY: d came from libdeflate_alloc_decompressor and is freed once.
    unsafe { libdeflate_free_decompressor(d) };
    r
}

fn c_gzip(content: &[u8], level: i32) -> Vec<u8> {
    // SAFETY: no preconditions; freed below.
    let c = unsafe { libdeflate_alloc_compressor(level) };
    // SAFETY: c is live.
    let bound = unsafe { libdeflate_deflate_compress_bound(c, content.len()) } + 64;
    let mut out = vec![0u8; bound];
    // SAFETY: c is live; content and out are valid for their lengths (out has the compress bound plus the gzip framing).
    let n = unsafe { libdeflate_gzip_compress(c, content.as_ptr() as *const c_void, content.len(), out.as_mut_ptr() as *mut c_void, out.len()) };
    // SAFETY: freed once.
    unsafe { libdeflate_free_compressor(c) };
    out.truncate(n);
    out
}

fn gz(content: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(6));
    e.write_all(content).unwrap();
    e.finish().unwrap()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

fn sample(rng: &mut Rng) -> Vec<u8> {
    let n = rng.below(3000);
    let alpha = 1 + rng.below(40);
    (0..n).map(|_| b'a' + rng.below(alpha) as u8).collect()
}

fn check(body: &[u8], what: &str) {
    let (ours, theirs) = (blocklist_decompress(body), c_blocklist_decompress(body));
    assert!(ours == theirs, "{what}: body len {}, ours {:?}, libdeflate {:?}", body.len(), ours.as_ref().map(|v| v.len()), theirs.as_ref().map(|v| v.len()));
}

#[test]
fn gzip_valid_trailing_multimember_badcrc_truncated_match_libdeflate() {
    let list = b"1.2.3.4-1.2.3.5:Example list\n6.7.8.9-6.7.8.10:Other\n".repeat(50);
    let g = gz(&list);
    check(&g, "valid");
    check(&gz(b""), "empty member");
    // trailing bytes after the member
    let mut t = g.clone();
    t.extend_from_slice(b"garbage after the member");
    check(&t, "trailing garbage");
    let mut t0 = g.clone();
    t0.extend_from_slice(&[0, 0, 0, 0]);
    check(&t0, "trailing zeros");
    // multi-member
    let mut mm = g.clone();
    mm.extend_from_slice(&gz(b"second member\n"));
    check(&mm, "multi-member");
    // bad CRC, bad ISIZE
    let mut bad = g.clone();
    let n = bad.len();
    bad[n - 8] ^= 0xff;
    check(&bad, "bad CRC");
    let mut bad = g.clone();
    bad[n - 1] ^= 0x01;
    check(&bad, "bad ISIZE");
    // truncations: every length
    for k in 0..g.len() {
        check(&g[..k], &format!("truncated at {k}"));
    }
    // header flags: FNAME, FEXTRA, FCOMMENT, FHCRC, bad magic, bad method, reserved flag
    let body = &g[10..];
    let mut h = vec![0x1f, 0x8b, 8, 0x08, 0, 0, 0, 0, 0, 3];
    h.extend_from_slice(b"name.txt\0");
    h.extend_from_slice(body);
    check(&h, "FNAME");
    let mut h = vec![0x1f, 0x8b, 8, 0x04, 0, 0, 0, 0, 0, 3, 3, 0, 1, 2, 3];
    h.extend_from_slice(body);
    check(&h, "FEXTRA");
    let mut h = vec![0x1f, 0x8b, 8, 0x10, 0, 0, 0, 0, 0, 3];
    h.extend_from_slice(b"comment\0");
    h.extend_from_slice(body);
    check(&h, "FCOMMENT");
    // FHCRC with the right header CRC16 is accepted by both; a WRONG header CRC16 is the one known divergence
    // (flate2 verifies it and falls back to the plain body, libdeflate skips the two bytes), see DEV rpcimpl.506.
    let hdr = [0x1f, 0x8b, 8, 0x02, 0, 0, 0, 0, 0, 3];
    let mut crc = flate2::Crc::new();
    crc.update(&hdr);
    let crc16 = (crc.sum() & 0xffff) as u16;
    let mut h = hdr.to_vec();
    h.extend_from_slice(&crc16.to_le_bytes());
    h.extend_from_slice(body);
    check(&h, "FHCRC good");
    let mut h = hdr.to_vec();
    h.extend_from_slice(&(crc16 ^ 1).to_le_bytes());
    h.extend_from_slice(body);
    assert_eq!(c_blocklist_decompress(&h).unwrap(), list, "libdeflate ignores the header CRC16");
    assert_eq!(blocklist_decompress(&h).unwrap(), h, "flate2 rejects a bad header CRC16: plain-body fallback");
    for flags in [0x20u8, 0x40, 0x80, 0xe0] {
        let mut h = vec![0x1f, 0x8b, 8, flags, 0, 0, 0, 0, 0, 3, 0x12, 0x34];
        h.extend_from_slice(body);
        check(&h, &format!("flags {flags:#x}"));
    }
    let mut h = g.clone();
    h[0] = 0x1e;
    check(&h, "bad magic");
    let mut h = g.clone();
    h[2] = 7;
    check(&h, "bad method");
    // stored (level 0) block and fast level
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::none());
    e.write_all(&list).unwrap();
    check(&e.finish().unwrap(), "stored");
    check(&c_gzip(&list, 1), "libdeflate level 1");
    check(&c_gzip(&list, 12), "libdeflate level 12");
    // plain bodies pass through
    check(b"", "empty body");
    check(b"1.2.3.4-1.2.3.5:Example list\n", "plain list");
    check(&[0x1f], "one byte");
    check(&[0x1f, 0x8b], "magic only");
}

#[test]
fn gzip_random_corruptions_match_libdeflate() {
    let mut rng = Rng(0x5eed_2300);
    for _ in 0..6000 {
        let data = sample(&mut rng);
        let mut g = if rng.below(2) == 0 { gz(&data) } else { c_gzip(&data, 1 + rng.below(12) as i32) };
        for _ in 0..rng.below(4) {
            match rng.below(5) {
                0 => {
                    let i = rng.below(g.len());
                    g[i] ^= 1 << rng.below(8);
                }
                1 => {
                    let i = rng.below(g.len());
                    g[i] = rng.next() as u8;
                }
                2 => {
                    let k = rng.below(g.len());
                    g.truncate(k.max(1));
                }
                3 => g.extend((0..rng.below(20)).map(|_| rng.next() as u8)),
                _ => {
                    let extra = gz(&sample(&mut rng));
                    g.extend_from_slice(&extra);
                }
            }
            if g.is_empty() {
                g.push(0);
            }
        }
        check(&g, "random corruption");
    }
}

#[test]
fn gzip_cap_matches_libdeflate() {
    // fixture: gzip -9 -n of 256 MiB + 1 zeros (BUG-20): above the cap, both reject
    let bomb: &[u8] = include_bytes!("fixtures/blocklist_bomb_256mib_plus1.gz");
    assert!(blocklist_decompress(bomb).is_err());
    assert_eq!(blocklist_decompress(bomb), c_blocklist_decompress(bomb));
    // exactly the cap is accepted by both
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    let chunk = vec![0u8; 1024 * 1024];
    for _ in 0..(CAP / chunk.len()) {
        e.write_all(&chunk).unwrap();
    }
    let at_cap = e.finish().unwrap();
    let ours = blocklist_decompress(&at_cap).expect("exactly the cap is accepted");
    assert_eq!(ours.len(), CAP);
    let theirs = c_blocklist_decompress(&at_cap).expect("libdeflate accepts exactly the cap");
    assert!(ours == theirs);
}

#[test]
fn rpc_gzip_round_trips_through_libdeflate_and_back() {
    let mut rng = Rng(0x5eed_2301);
    for i in 0..400 {
        let data: Vec<u8> = if i == 0 { Vec::new() } else { sample(&mut rng) };
        let ours = rpc_gzip(&data);
        // libdeflate decodes our gzip to the input
        assert_eq!(c_blocklist_decompress(&ours), Ok(data.clone()), "libdeflate decodes rpc_gzip");
        // we decode libdeflate's level-6 gzip to the input
        assert_eq!(blocklist_decompress(&c_gzip(&data, 6)), Ok(data.clone()), "flate2 decodes libdeflate gzip");
        // header: magic, deflate, no flags, OS byte present
        assert_eq!(&ours[..4], &[0x1f, 0x8b, 8, 0]);
    }
    // a JSON-like RPC body shrinks, as the "smaller than content" rule requires
    let body = br#"{"arguments":{"torrents":[{"id":1,"name":"example"},{"id":2,"name":"example"}]},"result":"success"}"#.repeat(20);
    assert!(rpc_gzip(&body).len() < body.len());
}
