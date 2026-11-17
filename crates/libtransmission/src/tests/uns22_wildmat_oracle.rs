// UNS-22 tests (not translated from upstream; no line format, no ledger row): the own safe port of
// wildmat (utils.rs tr_wildmat) against the C wildmat kept linked through tr-wildmat-sys (dev-dependency)
// as the oracle. Deterministic seed.
use crate::utils::tr_wildmat;
use std::os::raw::c_char;
use tr_wildmat_sys::DoMatch;

/// C tr_wildmat: `*` shortcut, else DoMatch > 0. Buffers are padded with NULs so the reads the C code
/// does past the terminator on malformed patterns ("foo[a-", trailing '\') see NUL, as the port assumes.
fn c_wildmat(text: &[u8], pattern: &[u8]) -> bool {
    let pad = |b: &[u8]| {
        // A C string ends at its first NUL; nothing after it may be visible to the C code.
        let mut v: Vec<u8> = b.iter().copied().take_while(|&c| c != 0).collect();
        v.extend_from_slice(&[0u8; 8]);
        v
    };
    let (t, p) = (pad(text), pad(pattern));
    if p[0] == b'*' && p[1] == 0 {
        return true;
    }
    // SAFETY: both buffers are NUL-terminated and padded with 8 NULs, so the over-reads of malformed patterns stay inside.
    unsafe { DoMatch(t.as_ptr() as *const c_char, p.as_ptr() as *const c_char) > 0 }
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

const PAT_ALPHABET: &[u8] = b"*?[]^\\-abc.\x80\xff";
const TEXT_ALPHABET: &[u8] = b"abc-.*?[]^\\\x80\xff";

fn random_bytes(rng: &mut Rng, alphabet: &[u8], max_len: usize, nul_chance: usize) -> Vec<u8> {
    let n = rng.below(max_len + 1);
    (0..n)
        .map(|_| if nul_chance > 0 && rng.below(nul_chance) == 0 { 0 } else { alphabet[rng.below(alphabet.len())] })
        .collect()
}

fn check(text: &[u8], pattern: &[u8]) {
    assert_eq!(tr_wildmat(text, pattern), c_wildmat(text, pattern), "text={text:?} pattern={pattern:?}");
}

#[test]
fn wildmat_known_forms_match_c() {
    let cases: &[(&str, &str)] = &[
        ("foo.torrent", "*.torrent"), ("abc", "a?c"), ("b", "[a-c]"), ("foo.txt", "*.torrent"), ("abd", "a?c"),
        ("", ""), ("", "*"), ("", "**"), ("", "?"), ("a", ""), ("abc", "*"), ("abc", "a*"), ("abc", "*c"), ("abc", "a*c"),
        ("abc", "*b*"), ("abcxxxxx", "*a*b*c*d"), ("a]b", "a[]]b"), ("a-b", "a[a-]b"), ("x", "[^a-c]"), ("b", "[^a-c]"),
        ("^", "[\\^]"), ("^", "[^^]"), ("a*b", "a\\*b"), ("axb", "a\\*b"), ("a\\b", "a\\\\b"), ("a", "a\\"), ("a", "[a-"),
        ("b", "[a-"), ("a", "[a"), ("-", "[-]"), ("-", "[--/]"), ("a", "[]"), ("]", "[]]"), ("192.168.1.5", "192.168.*.*"),
        ("192.168.1.5", "192.168.1.?"), ("localhost", "*.local*"), ("foo.example.com", "*.example.com"), ("\u{e9}", "[\u{e0}-\u{ff}]"),
        ("\u{e9}", "?"), ("\u{e9}\u{e9}", "??"), ("\u{e9}", "[^a]"), ("-adobe-courier-bold-o-normal--12-120-75-75-m-70-iso8859-1", "-*-*-*-*-*-*-12-*-*-*-m-*-*-*"),
        ("-adobe-courier-bold-o-normal--12-120-75-75-X-70-iso8859-1", "-*-*-*-*-*-*-12-*-*-*-m-*-*-*"),
    ];
    for (t, p) in cases {
        check(t.as_bytes(), p.as_bytes());
    }
    // NUL cuts both strings.
    check(b"ab\0cd", b"ab");
    check(b"ab", b"ab\0cd");
    check(b"ab", b"*\0x");
}

#[test]
fn wildmat_random_patterns_match_c() {
    let mut rng = Rng(0x5eed_2022);
    for _ in 0..400_000 {
        let pattern = random_bytes(&mut rng, PAT_ALPHABET, 9, 0);
        let text = random_bytes(&mut rng, TEXT_ALPHABET, 9, 0);
        check(&text, &pattern);
    }
}

#[test]
fn wildmat_random_with_nuls_match_c() {
    let mut rng = Rng(0x5eed_2023);
    for _ in 0..100_000 {
        let pattern = random_bytes(&mut rng, PAT_ALPHABET, 9, 12);
        let text = random_bytes(&mut rng, TEXT_ALPHABET, 9, 12);
        check(&text, &pattern);
    }
}

#[test]
fn wildmat_texts_derived_from_patterns_match_c() {
    // Text built from the pattern itself (wildcards replaced by random filler) so that matches are common.
    let mut rng = Rng(0x5eed_2024);
    let mut matches = 0u32;
    for _ in 0..200_000 {
        let pattern = random_bytes(&mut rng, b"*?[]^\\-abc", 8, 0);
        let mut text = Vec::new();
        for &c in &pattern {
            match c {
                b'*' => text.extend((0..rng.below(3)).map(|_| b"abc-"[rng.below(4)])),
                b'?' | b'[' | b']' | b'^' | b'\\' | b'-' if rng.below(2) == 0 => text.push(b'a'),
                _ => text.push(c),
            }
        }
        if tr_wildmat(&text, &pattern) {
            matches += 1;
        }
        check(&text, &pattern);
    }
    assert!(matches > 1000, "derived texts should match often, got {matches}");
}

#[test]
fn wildmat_exhaustive_short_matches_c() {
    // Every pattern up to length 4 over the metacharacters and two letters, against every text up to length 3.
    let pa: &[u8] = b"*?[]^\\-ab";
    let ta: &[u8] = b"ab-^";
    let mut texts: Vec<Vec<u8>> = vec![vec![]];
    for len in 1..=3 {
        let n = ta.len().pow(len as u32);
        for k in 0..n {
            let mut k2 = k;
            texts.push((0..len).map(|_| { let c = ta[k2 % ta.len()]; k2 /= ta.len(); c }).collect());
        }
    }
    let mut pats: Vec<Vec<u8>> = vec![vec![]];
    for len in 1..=4 {
        let n = pa.len().pow(len as u32);
        for k in 0..n {
            let mut k2 = k;
            pats.push((0..len).map(|_| { let c = pa[k2 % pa.len()]; k2 /= pa.len(); c }).collect());
        }
    }
    for p in &pats {
        for t in &texts {
            check(t, p);
        }
    }
}
