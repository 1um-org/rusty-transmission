// PORT-02d tests (user, D-695, D-697): the library tests of libpsl (third-party/libpsl/tests/) migrated to Rust and run
// against the own port of the builtin-list lookup (web_utils.rs, mod psl_port) through what web_utils.rs exposes:
// `psl_registrable_domain`, `psl_to_lower`. Expected values are read from the C test sources (file:line in comments),
// not from our output and not from the oracle (the oracle comparison stays in uns24_psl_oracle.rs).
//
// Mapping of the C API to what we have (see docs/audit/batches/P02/B81-P02d-note.md):
// - psl_builtin() context: the only list we port; PSL_FILE of the C tests is list/public_suffix_list.dat, the file the builtin
//   data is generated from, so psl_load_file(PSL_FILE) and psl_builtin() answer the same here.
// - psl_is_public_suffix(psl, d): `is_public_suffix` is private to mod psl_port. psl_registrable_domain returns None exactly
//   when `is_public_suffix` holds for the whole name (psl.c:1138, at most 8 labels), so `is_public` below asks it that way,
//   after dropping one leading '.' the way psl.c:841-842 does inside is_public_suffix.
// - psl_str_to_utf8lower: `psl_to_lower` (no runtime IDN library, the bundled upstream build, see psl.c:1804-1816, 1980).
use crate::web_utils::{psl_registrable_domain, psl_to_lower};

const LIST: &str =
    include_str!("../../../../upstream/third-party/libpsl/list/public_suffix_list.dat");
const TEST_PSL: &str =
    include_str!("../../../../upstream/third-party/libpsl/list/tests/test_psl.txt");

/// psl_is_public_suffix(psl_builtin(), domain) for PSL_TYPE_ANY, see the header comment.
fn is_public(domain: &[u8]) -> bool {
    let domain = domain.strip_prefix(b".").unwrap_or(domain);
    assert!(
        domain.iter().filter(|&&c| c == b'.').count() < 8,
        "more than 8 labels are cut by psl_registrable_domain"
    );
    psl_registrable_domain(domain).is_none()
}

// test-is-public.c:60-87 { domain, result, no_star_result }; only `result` (PSL_TYPE_ANY) applies, see the note.
// The NULL entry (test-is-public.c:83) has no counterpart: a Rust slice cannot be NULL.
const TEST_IS_PUBLIC: &[(&[u8], bool)] = &[
    (b"www.example.com", false),
    (b"com.ar", true),
    (b"www.com.ar", false),
    (b"cc.ar.us", true),
    (b".cc.ar.us", true),
    (b"www.cc.ar.us", false),
    (b"www.ck", false), // exception from *.ck
    (b"abc.www.ck", false),
    (b"xxx.ck", true),
    (b"www.xxx.ck", false),
    (b"\xe5\x95\x86\xe6\xa0\x87", true), // "\345\225\206\346\240\207", xn--czr694b
    (b"www.\xe5\x95\x86\xe6\xa0\x87", false),
    (b"name", true),
    (b".name", true),
    (b"his.name", false),
    (b".his.name", false),
    (b"forgot.his.name", true),
    (b".forgot.his.name", true),
    (b"whoever.his.name", false),
    (b"whoever.forgot.his.name", false),
    (b".", true),                     // special case
    (b"", true),                      // special case
    (b"adfhoweirh", true),            // unknown TLD
    (b"compute.amazonaws.com", true), // special rule *.compute.amazonaws.com
    (b"y.compute.amazonaws.com", true),
    (b"x.y.compute.amazonaws.com", false),
];

// test-is-public-builtin.c:60-93: the table of test-is-public.c plus the xn--czr694b, platformsh.site and yokohama.jp rows.
const TEST_IS_PUBLIC_BUILTIN: &[(&[u8], bool)] = &[
    (b"www.example.com", false),
    (b"com.ar", true),
    (b"www.com.ar", false),
    (b"cc.ar.us", true),
    (b".cc.ar.us", true),
    (b"www.cc.ar.us", false),
    (b"www.ck", false),
    (b"abc.www.ck", false),
    (b"xxx.ck", true),
    (b"www.xxx.ck", false),
    (b"\xe5\x95\x86\xe6\xa0\x87", true),
    (b"www.\xe5\x95\x86\xe6\xa0\x87", false),
    (b"xn--czr694b", true),
    (b"www.xn--czr694b", false),
    (b"name", true),
    (b".name", true),
    (b"his.name", false),
    (b".his.name", false),
    (b"forgot.his.name", true),
    (b".forgot.his.name", true),
    (b"whoever.his.name", false),
    (b"whoever.forgot.his.name", false),
    (b"whatever.platformsh.site", true),
    (b".platformsh.site", true),
    (b"whatever.yokohama.jp", true),
    (b".yokohama.jp", true),
    (b".", true),
    (b"", true),
    (b"adfhoweirh", true),
    (b"compute.amazonaws.com", true),
    (b"y.compute.amazonaws.com", true),
    (b"x.y.compute.amazonaws.com", false),
];

fn check_table(table: &[(&[u8], bool)]) {
    for (domain, expected) in table {
        assert_eq!(
            is_public(domain),
            *expected,
            "psl_is_public_suffix({}) expected {}",
            String::from_utf8_lossy(domain),
            expected
        );
    }
}

// test-is-public.c:97-106: the first loop, psl_is_public_suffix for every row of the table.
#[test]
fn p02d_is_public_suffix_table() {
    check_table(TEST_IS_PUBLIC);
}

// test-is-public-builtin.c:102-111: the same loop against psl_builtin(), with the three extra row groups.
#[test]
fn p02d_is_public_suffix_builtin_table() {
    check_table(TEST_IS_PUBLIC_BUILTIN);
}

// test-is-public.c:81-83 and test-is-public-builtin.c:87-89: ".", "" and an unknown TLD are public suffixes (the prevailing
// '*' rule, psl.c:856-861); the NULL row is not reachable (see the header comment).
#[test]
fn p02d_special_cases_are_public() {
    assert!(is_public(b"."));
    assert!(is_public(b""));
    assert!(is_public(b"adfhoweirh"));
}

// test-is-public.c:144 psl_str_to_utf8lower("www.example.com", ...) succeeds; the "\374bel.de" calls (test-is-public.c:153, 156)
// are not ASCII, so without libicu/libidn they return an error (psl.c:1980 returns the initial PSL_ERR_INVALID_ARG).
#[test]
fn p02d_str_to_utf8lower_ascii_and_non_ascii() {
    assert_eq!(
        psl_to_lower(b"www.example.com"),
        Some(b"www.example.com".to_vec())
    );
    assert_eq!(
        psl_to_lower(b"WwW.Example.COM"),
        Some(b"www.example.com".to_vec())
    ); // psl.c:1815
    assert_eq!(psl_to_lower(b"\xfcbel.de"), None); // test-is-public.c:153, "\374bel.de"
    assert_eq!(psl_to_lower(b"www.\xc3\x98yer.no"), None); // test-registrable-domain.c:115 uppercase O-slash, ICU only
}

// test-is-public.c:178 calls psl_registrable_domain(psl, "www.example.com") and checks nothing; the expected offset 4 is derived from
// test_psl.txt:33 (`b.example.com -> example.com`, same rule) and test-is-public.c:60 (example.com is not public, www.example.com is not public).
#[test]
fn p02d_registrable_domain_www_example_com() {
    assert_eq!(psl_registrable_domain(b"www.example.com"), Some(4));
}

/// test-registrable-domain.c:46-77 testx(): lower-case with psl_str_to_utf8lower (a failure is ignored without a runtime IDN
/// library, test-registrable-domain.c:56-66), then psl_registrable_domain, then compare the returned substring.
fn testx(domain: &[u8], expected: Option<&[u8]>) {
    let lower = psl_to_lower(domain);
    let domain: &[u8] = lower.as_deref().unwrap_or(domain);
    let result = psl_registrable_domain(domain).map(|off| &domain[off..]);
    assert_eq!(
        result,
        expected,
        "psl_registrable_domain({}) expected {:?}",
        String::from_utf8_lossy(domain),
        expected.map(String::from_utf8_lossy)
    );
}

// test-registrable-domain.c:100-147 the fixed cases that apply (the NULL contexts and domains, the WITH_LIBICU uppercase row and
// the WITH_LIBIDN/WITH_LIBIDN2/WITH_LIBICU ISO-8859-15 rows do not apply, see the note).
#[test]
fn p02d_registrable_domain_fixed_cases() {
    // :119 Norwegian with lowercase oe, "www.\303\270yer.no"
    testx(b"www.\xc3\xb8yer.no", Some(b"www.\xc3\xb8yer.no"));
    // :141, :144, :147 "whoever.forgot.his.name", "forgot.his.name", "his.name"
    testx(b"whoever.forgot.his.name", Some(b"whoever.forgot.his.name"));
    testx(b"forgot.his.name", None);
    testx(b"his.name", Some(b"his.name"));
}

// test-registrable-domain.c:128-138: single-label inputs of 254..257 bytes, starting with '\370' or with "\303\270", have no
// registrable domain (the ISO-8859-15 variant ignores the encoding argument, psl.c:1793: it is only a parameter).
#[test]
fn p02d_registrable_domain_long_labels() {
    for it in 254usize..=257 {
        let mut lbuf = vec![b'a'; it];
        lbuf[0] = 0o370;
        testx(&lbuf, None);
        lbuf[0] = 0o303;
        lbuf[1] = 0o270;
        testx(&lbuf, None);
    }
}

/// One checkPublicSuffix(domain, expected) line of list/tests/test_psl.txt, parsed like the sscanf formats of
/// test-registrable-domain.c:161-174: `checkPublicSuffix ( '<d>' , '<e>' ) ;` where either argument may be `null`.
fn parse_check_line(p: &str) -> Option<(Option<String>, Option<String>)> {
    fn arg(s: &str) -> Option<(Option<String>, &str)> {
        let s = s.trim_start();
        if let Some(r) = s.strip_prefix("null") {
            return Some((None, r));
        }
        let r = s.strip_prefix('\'')?;
        let end = r.find('\'')?;
        Some((Some(r[..end].to_string()), &r[end + 1..]))
    }
    let r = p
        .strip_prefix("checkPublicSuffix")?
        .trim_start()
        .strip_prefix('(')?;
    let (d, r) = arg(r)?;
    let r = r.trim_start().strip_prefix(',')?;
    let (e, r) = arg(r)?;
    let r = r.trim_start().strip_prefix(')')?;
    r.trim_start().strip_prefix(';')?;
    Some((d, e))
}

// test-registrable-domain.c:149-188: every checkPublicSuffix line of list/tests/test_psl.txt (PSL_TESTFILE).
#[test]
fn p02d_registrable_domain_test_psl_txt() {
    let mut n = 0;
    for buf in TEST_PSL.lines() {
        let p = buf.trim_start_matches([' ', '\t', '\r', '\n']);
        if p.is_empty() || p.starts_with("//") {
            continue; // :155-156 ignore comments and blank lines
        }
        let (domain, expected) = parse_check_line(p)
            .unwrap_or_else(|| panic!("Malformed line from test_psl.txt: {buf}"));
        match domain {
            // psl_registrable_domain(psl, NULL) is NULL (psl.c:1119); only the (null, null) row exists in the file
            None => assert!(expected.is_none(), "null domain with expected {expected:?}"),
            Some(d) => testx(d.as_bytes(), expected.as_deref().map(str::as_bytes)),
        }
        n += 1;
    }
    // the file has 78 uncommented checkPublicSuffix lines (grep -c '^checkPublicSuffix' test_psl.txt)
    assert_eq!(n, 78);
}

// test-is-public-all.c:82-109 test_type_any(): with PSL_TYPE_ANY the expectation is the same for every type column; the
// PSL_TYPE_ICANN, PSL_TYPE_PRIVATE and *_NO_STAR_RULE variants (:90-108) are not ported (see the note).
fn test_ps(domain: &[u8], expected: bool) {
    assert_eq!(
        is_public(domain),
        expected,
        "psl_is_public_suffix2({}, PSL_TYPE_ANY)={} expected {}",
        String::from_utf8_lossy(domain),
        !expected,
        expected
    );
}

// test-is-public-all.c:111-135 test_psl_entry(): the expectations for one rule of the list.
fn test_psl_entry(domain: &str) {
    if let Some(exception) = domain.strip_prefix('!') {
        // an exception to a wildcard, e.g. !www.ck (wildcard is *.ck)
        test_ps(exception.as_bytes(), false); // the exception itself is not a PS
        if let Some(i) = domain.find('.') {
            test_ps(domain[i..].as_bytes(), true); // the related wildcard domain is a PS
        }
    } else if domain.starts_with('*') {
        // a wildcard, e.g. *.ck or *.platform.sh: '*.platform.sh' -> 'y.x.platform.sh'
        let xdomain = format!("y.x{}", &domain[1..]);
        test_ps(domain[1..].as_bytes(), true); // the domain without wildcard is a PS
        test_ps(xdomain[2..].as_bytes(), true); // random wildcard-matching domain is a PS...
        test_ps(xdomain.as_bytes(), false); // ... but sub domain is not
    } else {
        test_ps(domain.as_bytes(), true); // Any normal PSL entry
    }
}

// test-is-public-all.c:163-200: every rule of list/public_suffix_list.dat (PSL_FILE; psl and psl_builtin() are the same list here)
// through test_psl_entry. The type of the section (:172-183) only selects the ICANN/PRIVATE columns, which are not ported.
#[test]
fn p02d_is_public_suffix_all_rules() {
    let mut rules = 0;
    for line in LIST.lines() {
        let line = line.trim_start_matches([' ', '\t', '\r', '\n']);
        if line.is_empty() || line.starts_with("//") {
            continue; // :169-170 skip empty lines, :172 skip comments
        }
        // :188 parse suffix rule: up to the first white space
        let rule = line.split([' ', '\t', '\r', '\n']).next().unwrap();
        test_psl_entry(rule);
        rules += 1;
    }
    assert!(rules > 8000, "only {rules} rules ran");
}
