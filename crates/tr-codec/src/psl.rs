//! Public Suffix List (PSL) lookup using a packed sorted binary table.

use std::cmp::Ordering;

const PSL_BIN: &[u8] = include_bytes!("../data/psl.bin");
const PLAIN: u8 = 1;
const WILD: u8 = 2;
const EXC: u8 = 4;
const OFF_MASK: usize = 0x00ff_ffff;

fn lookup_embedded(key: &[u8]) -> Option<u8> {
    let u32_le = |o: usize| Some(u32::from_le_bytes(PSL_BIN.get(o..o + 4)?.try_into().ok()?));
    let count = (!key.is_empty() && key.len() < 255).then(|| u32_le(0))?? as usize;
    let blob = PSL_BIN.get(count.checked_add(1)?.checked_mul(4)?.checked_add(4)?..)?;
    let (mut lo, mut hi) = (0usize, count);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let (cur, next) = (u32_le(4 + mid * 4)?, u32_le(8 + mid * 4)?);
        let entry = blob.get((cur as usize & OFF_MASK)..(next as usize & OFF_MASK))?;
        match entry.cmp(key) {
            Ordering::Less => lo = mid + 1,
            Ordering::Greater => hi = mid,
            Ordering::Equal => return Some((cur >> 24) as u8),
        }
    }
    None
}

fn is_ps_flags(flags: u8, parent_flags: u8) -> bool {
    (flags & EXC) == 0 && ((flags & (PLAIN | WILD)) != 0 || (parent_flags & WILD) != 0)
}

fn domain_tail(domain: &str) -> Option<(usize, &str)> {
    let ok = !domain.starts_with('.') && domain.contains('.');
    let start = ok.then(|| domain.rmatch_indices('.').nth(8).map_or(0, |(i, _)| i + 1))?;
    Some((start, domain.get(start..)?))
}

fn with_lower<R>(s: &str, f: impl FnOnce(&[u8]) -> R) -> R {
    let mut buf = [0u8; 255];
    if let Some(b) = s.is_ascii().then(|| buf.get_mut(..s.len())).flatten() {
        b.copy_from_slice(s.as_bytes());
        b.make_ascii_lowercase();
        return f(b);
    }
    f(s.to_lowercase().as_bytes())
}

fn ps_with_dots(domain: &str, f: impl FnOnce(&str) -> bool) -> bool {
    let d = domain.strip_prefix('.').unwrap_or(domain);
    let n = d.bytes().filter(|&b| b == b'.').take(255).count();
    if n == 0 || n == 255 { n == 0 } else { f(d) }
}

/// Returns the registrable domain (eTLD+1) of `domain` using the embedded PSL.
pub fn registrable_domain(domain: &str) -> Option<&str> {
    let (start, tail) = domain_tail(domain)?;
    with_lower(tail, |low| {
        let (mut offs, mut n) = ([(start, 0usize); 9], 1usize);
        let mut l_it = low.iter().enumerate().filter(|&(_, &b)| b == b'.');
        for (di, _) in tail.match_indices('.') {
            if let (Some((li, _)), Some(s)) = (l_it.next(), offs.get_mut(n)) {
                (*s, n) = ((start + di + 1, li + 1), n + 1);
            }
        }
        let (mut reg, mut cur_f) = (None, lookup_embedded(low).unwrap_or(0));
        for w in offs.get(..n)?.windows(2) {
            let [(d, _), (_, nl)] = *w else { break };
            let nf = lookup_embedded(low.get(nl..).unwrap_or_default()).unwrap_or(0);
            if is_ps_flags(cur_f, nf) {
                break;
            }
            (reg, cur_f) = (domain.get(d..), nf);
        }
        reg
    })
}

/// Returns `true` if `domain` is a public suffix according to the embedded PSL.
pub fn is_public_suffix(domain: &str) -> bool {
    ps_with_dots(domain, |d| {
        with_lower(d, |low| {
            let lu = |b: &[u8]| lookup_embedded(b).unwrap_or(0);
            low.iter()
                .position(|&b| b == b'.')
                .is_none_or(|dot| is_ps_flags(lu(low), lu(low.get(dot + 1..).unwrap_or_default())))
        })
    })
}

struct Cand<'a>(usize, &'a str, u8, u8);

fn lower_cands<'a>(start: usize, tail: &'a str, low: &'a str) -> Vec<Cand<'a>> {
    let d = std::iter::once(start).chain(tail.match_indices('.').map(|(i, _)| start + i + 1));
    let l = std::iter::once(0).chain(low.match_indices('.').map(|(i, _)| i + 1));
    d.zip(l)
        .filter_map(|(o, lo)| Some(Cand(o, low.get(lo..)?, 0, 0)))
        .collect()
}

fn parse_rule(raw: &str) -> Option<(u8, &str)> {
    let s = raw.trim_ascii();
    if s.is_empty() || s.starts_with("//") || s.len() >= 255 {
        return None;
    }
    let (k, r) = s
        .strip_prefix('!')
        .map(|r| (EXC, r))
        .or_else(|| s.strip_prefix("*.").map(|r| (WILD, r)))
        .unwrap_or((PLAIN, s));
    (!r.is_empty()).then_some((k, r))
}

fn apply_psl_rules(psl_list: &str, cs: &mut [Cand<'_>]) {
    let tld = cs
        .last()
        .and_then(|c| c.1.rsplit('.').next())
        .unwrap_or("")
        .as_bytes();
    for raw in psl_list.lines() {
        if !raw.trim_ascii_end().as_bytes().ends_with(tld) {
            continue;
        }
        if let Some((k, rule)) = parse_rule(raw)
            && let Some(i) = cs.iter().position(|c| c.1 == rule)
        {
            if let Some(c) = cs.get_mut(i) {
                c.2 |= k;
            }
            if let Some(p) = i
                .checked_sub(1)
                .filter(|_| k == WILD)
                .and_then(|j| cs.get_mut(j))
            {
                p.3 |= WILD;
            }
        }
    }
}

/// Returns the registrable domain (eTLD+1) of `domain` against a custom PSL string.
pub fn registrable_domain_from_list<'a>(domain: &'a str, psl_list: &str) -> Option<&'a str> {
    let (start, tail) = domain_tail(domain)?;
    let low = tail.to_lowercase();
    let mut cands = lower_cands(start, tail, &low);
    apply_psl_rules(psl_list, &mut cands);
    cands
        .iter()
        .take_while(|c| c.1.contains('.') && !is_ps_flags(c.2, c.3))
        .last()
        .and_then(|c| domain.get(c.0..))
}

/// Returns `true` if `domain` is a public suffix according to a custom PSL string.
pub fn is_public_suffix_from_list(domain: &str, psl_list: &str) -> bool {
    ps_with_dots(domain, |d| {
        let low = d.to_lowercase();
        low.split_once('.').is_none_or(|(_, parent)| {
            let mut cands = [Cand(0, &low, 0, 0), Cand(0, parent, 0, 0)];
            apply_psl_rules(psl_list, &mut cands);
            cands.first().is_some_and(|c| is_ps_flags(c.2, c.3))
        })
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{
        is_public_suffix as ps, is_public_suffix_from_list as psl, registrable_domain as rd,
        registrable_domain_from_list as rdl, *,
    };

    const PSL_DAT: &str = include_str!("../data/public_suffix_list.dat");

    fn dat_map() -> BTreeMap<&'static str, u8> {
        let mut map = BTreeMap::new();
        for (k, r) in PSL_DAT.lines().filter_map(parse_rule) {
            *map.entry(r).or_default() |= k;
        }
        map
    }

    fn map_eval<'a>(d: &'a str, map: &BTreeMap<&str, u8>) -> (bool, Option<&'a str>) {
        let f = |s: &str| map.get(s).copied().unwrap_or(0);
        let is_ps = ps_with_dots(d, |s| {
            let l = s.to_lowercase();
            l.split_once('.')
                .is_none_or(|(_, p)| is_ps_flags(f(&l), f(p)))
        });
        let reg = domain_tail(d).and_then(|(st, tail)| {
            let low = tail.to_lowercase();
            lower_cands(st, tail, &low)
                .windows(2)
                .take_while(|w| matches!(w, [c, p] if !is_ps_flags(f(c.1), f(p.1))))
                .last()
                .and_then(|w| d.get(w.first()?.0..))
        });
        (is_ps, reg)
    }

    #[test]
    fn icann_and_private_domains() {
        assert!(rd("www.example.com") == Some("example.com") && ps("co.uk") && ps(".co.uk"));
        assert!(rd("SUB.EXAMPLE.CO.UK") == Some("EXAMPLE.CO.UK") && ps("github.io"));
        assert!(rd("alice.github.io") == Some("alice.github.io") && !ps("example.com"));
        let none = "co.uk|github.io|com||.example.com";
        assert!(none.split('|').all(|d| rd(d).is_none()));
    }

    #[test]
    fn wildcard_exception_and_unicode() {
        assert!(ps("ck") && ps("foo.ck") && !ps("www.ck") && rd("www.ck") == Some("www.ck"));
        assert!(rd("sub.www.ck") == Some("www.ck") && rd("sub.foo.ck") == Some("sub.foo.ck"));
        assert_eq!(rd("www.Bücher.DE"), Some("Bücher.DE"));
        assert_eq!(rd("1.2.3.4.5.6.7.8.9.10.com"), Some("10.com"));
        assert_eq!(rd("a.city.kawasaki.jp"), Some("city.kawasaki.jp"));
    }

    #[test]
    fn custom_list_and_bounds() {
        let list = "// comment\n  *.foo.bar  \n!ex.foo.bar\nforgot.his.name\nname\n";
        assert!(psl("foo.bar", list) && psl("a.foo.bar", list) && !psl("ex.foo.bar", list));
        assert!(rdl("ex.foo.bar", list) == Some("ex.foo.bar") && psl("", list) && psl("tld", list));
        assert_eq!(rdl("a.forgot.his.name", list), Some("a.forgot.his.name"));
        assert_eq!(rdl("a.his.name", list), Some("his.name"));
        let long_rule = "a.".repeat(130) + "com";
        assert!(!psl(&long_rule, &long_rule) && !psl(&("a.".repeat(255) + "com"), list));
    }

    #[test]
    fn psl_bin_matches_public_suffix_list_dat() {
        let map = dat_map();
        let (mut exp, mut blob) = (Vec::with_capacity(PSL_BIN.len()), Vec::new());
        exp.extend_from_slice(&(map.len() as u32).to_le_bytes());
        for (&r, &f) in &map {
            let e = (blob.len() as u32 & OFF_MASK as u32) | (u32::from(f) << 24);
            exp.extend_from_slice(&e.to_le_bytes());
            blob.extend_from_slice(r.as_bytes());
        }
        exp.extend_from_slice(&(blob.len() as u32).to_le_bytes());
        exp.extend_from_slice(&blob);
        assert_eq!(PSL_BIN, exp.as_slice());
    }

    fn suffix2(s: &str) -> Option<&str> {
        let mut it = s.rmatch_indices('.');
        it.next()?;
        Some(it.next().map_or(s, |(i, _)| s.get(i + 1..).unwrap_or(s)))
    }

    #[test]
    fn embedded_matches_from_list_exhaustively() {
        let map = dat_map();
        let (mut by_tld1, mut by_s2) = (BTreeMap::<_, String>::new(), BTreeMap::<_, String>::new());
        let mut count = 0usize;
        for line in PSL_DAT.lines() {
            if let Some((_, rule)) = parse_rule(line) {
                count += 1;
                let b = match suffix2(rule) {
                    Some(s2) => by_s2.entry(s2).or_default(),
                    None => by_tld1.entry(rule).or_default(),
                };
                b.push_str(line);
                b.push('\n');
            }
        }
        assert!(map.len() == 9_564 && count == 9_564);
        let eq = |d: &str, l: &str| assert_eq!((ps(d), rd(d)), (psl(d, l), rdl(d, l)), "{d}");
        let mut buf = String::new();
        for (&rule, &flags) in &map {
            assert_eq!(lookup_embedded(rule.as_bytes()), Some(flags), "{rule}");
            let (sub, deep) = (format!("leaf.{rule}"), format!("x.leaf.{rule}"));
            [rule, &sub, &deep]
                .into_iter()
                .for_each(|d| assert_eq!((ps(d), rd(d)), map_eval(d, &map), "{d}"));
            let tld = rule.rsplit('.').next().unwrap_or(rule);
            for d in [rule, sub.as_str()] {
                buf.clear();
                by_tld1.get(tld).into_iter().for_each(|s| buf.push_str(s));
                suffix2(d)
                    .and_then(|s2| by_s2.get(s2))
                    .into_iter()
                    .for_each(|s| buf.push_str(s));
                eq(d, &buf);
                if (flags & (WILD | EXC)) != 0 {
                    eq(d, PSL_DAT);
                }
            }
        }
        let edges = "|.|..|..ck|..co.uk|com|example.com.|a.|co.uk.|WWW.EXAMPLE.CO.UK|\
            www.Bücher.DE|sub.公司.香港|WWW.КОМ.УКР|1.2.3.4.5.6.7.8.9.10.co.uk";
        edges.split('|').for_each(|d| eq(d, PSL_DAT));
        eq(&("a".repeat(260) + ".ck"), PSL_DAT);
        eq(&("sub.".to_owned() + &"b".repeat(260) + ".co.uk"), PSL_DAT);
        eq(&("x.".repeat(255) + "com"), PSL_DAT);
    }
}
