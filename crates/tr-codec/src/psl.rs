//! Public Suffix List (PSL) lookup using embedded Mozilla PSL data.

const PSL_DATA: &str = include_str!("../data/public_suffix_list.dat");

#[derive(Clone, Copy)]
enum RuleKind {
    Plain,
    Wildcard,
    Exception,
}

struct Candidate<'a> {
    offset: usize,
    lower: &'a str,
    has_exception: bool,
    has_exact: bool,
    has_wildcard: bool,
}

impl<'a> Candidate<'a> {
    fn new(offset: usize, lower: &'a str) -> Self {
        Self {
            offset,
            lower,
            has_exception: false,
            has_exact: false,
            has_wildcard: false,
        }
    }

    fn is_public_suffix(&self) -> bool {
        !self.lower.contains('.') || (!self.has_exception && (self.has_exact || self.has_wildcard))
    }
}

fn parse_rule(raw: &str) -> Option<(RuleKind, &str)> {
    let line = raw.trim_ascii();
    if line.is_empty() || line.starts_with("//") || line.len() >= 255 {
        return None;
    }
    if let Some(rest) = line.strip_prefix('!') {
        (!rest.is_empty()).then_some((RuleKind::Exception, rest))
    } else if let Some(rest) = line.strip_prefix("*.") {
        (!rest.is_empty()).then_some((RuleKind::Wildcard, rest))
    } else {
        Some((RuleKind::Plain, line))
    }
}

fn apply_psl_rules(psl_list: &str, candidates: &mut [Candidate<'_>]) {
    for raw in psl_list.lines() {
        let Some((kind, rule)) = parse_rule(raw) else {
            continue;
        };
        let Some(idx) = candidates.iter().position(|c| c.lower == rule) else {
            continue;
        };
        if let Some(cand) = candidates.get_mut(idx) {
            match kind {
                RuleKind::Exception => cand.has_exception = true,
                RuleKind::Plain | RuleKind::Wildcard => cand.has_exact = true,
            }
        }
        if matches!(kind, RuleKind::Wildcard)
            && let Some(prev) = idx.checked_sub(1).and_then(|p| candidates.get_mut(p))
        {
            prev.has_wildcard = true;
        }
    }
}

/// Returns the registrable domain (eTLD+1) of `domain` using the embedded PSL.
pub fn registrable_domain(domain: &str) -> Option<&str> {
    registrable_domain_from_list(domain, PSL_DATA)
}

/// Returns `true` if `domain` is a public suffix according to the embedded PSL.
pub fn is_public_suffix(domain: &str) -> bool {
    is_public_suffix_from_list(domain, PSL_DATA)
}

/// Returns the registrable domain (eTLD+1) of `domain` against a custom PSL string.
pub fn registrable_domain_from_list<'a>(domain: &'a str, psl_list: &str) -> Option<&'a str> {
    if domain.is_empty() || domain.starts_with('.') {
        return None;
    }
    // Cap to the rightmost 9 labels (8 dots), matching libpsl's psl_registrable_domain.
    let start = domain
        .rmatch_indices('.')
        .nth(8)
        .map_or(0, |(idx, _)| idx + 1);
    let tail = domain.get(start..)?;
    let lower_tail = tail.to_lowercase();
    let dom_offs =
        std::iter::once(start).chain(tail.match_indices('.').map(|(i, _)| start + i + 1));
    let low_offs = std::iter::once(0).chain(lower_tail.match_indices('.').map(|(i, _)| i + 1));
    let mut candidates: Vec<Candidate<'_>> = dom_offs
        .zip(low_offs)
        .filter_map(|(off, low)| lower_tail.get(low..).map(|l| Candidate::new(off, l)))
        .collect();
    apply_psl_rules(psl_list, &mut candidates);
    let mut regdom = None;
    for cand in &candidates {
        if cand.is_public_suffix() {
            break;
        }
        regdom = domain.get(cand.offset..);
    }
    regdom
}

/// Returns `true` if `domain` is a public suffix according to a custom PSL string.
pub fn is_public_suffix_from_list(domain: &str, psl_list: &str) -> bool {
    let domain = domain.strip_prefix('.').map_or(domain, |s| s);
    let dots = domain.bytes().filter(|&b| b == b'.').take(255).count();
    if dots == 0 || dots == 255 {
        return dots == 0;
    }
    let lower = domain.to_lowercase();
    let Some((_, parent)) = lower.split_once('.') else {
        return true;
    };
    let mut candidates = [Candidate::new(0, &lower), Candidate::new(0, parent)];
    apply_psl_rules(psl_list, &mut candidates);
    candidates.first().is_some_and(Candidate::is_public_suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icann_and_private_domains() {
        assert_eq!(registrable_domain("www.example.com"), Some("example.com"));
        assert_eq!(
            registrable_domain("SUB.EXAMPLE.CO.UK"),
            Some("EXAMPLE.CO.UK")
        );
        assert_eq!(
            registrable_domain("alice.github.io"),
            Some("alice.github.io")
        );
        assert_eq!(registrable_domain("co.uk"), None);
        assert_eq!(registrable_domain("github.io"), None);
        assert_eq!(registrable_domain("com"), None);
        assert_eq!(registrable_domain(""), None);
        assert_eq!(registrable_domain(".example.com"), None);
        assert!(is_public_suffix("co.uk"));
        assert!(is_public_suffix(".co.uk"));
        assert!(is_public_suffix("github.io"));
        assert!(!is_public_suffix("example.com"));
    }

    #[test]
    fn wildcard_exception_and_unicode() {
        assert!(is_public_suffix("ck"));
        assert!(is_public_suffix("foo.ck"));
        assert!(!is_public_suffix("www.ck"));
        assert_eq!(registrable_domain("www.ck"), Some("www.ck"));
        assert_eq!(registrable_domain("sub.www.ck"), Some("www.ck"));
        assert_eq!(registrable_domain("sub.foo.ck"), Some("sub.foo.ck"));
        assert_eq!(
            registrable_domain("a.city.kawasaki.jp"),
            Some("city.kawasaki.jp")
        );
        assert_eq!(registrable_domain("www.Bücher.DE"), Some("Bücher.DE"));
        assert_eq!(
            registrable_domain("1.2.3.4.5.6.7.8.9.10.com"),
            Some("10.com")
        );
    }

    #[test]
    fn custom_list_and_bounds() {
        let list = "// comment\n  *.foo.bar  \n!ex.foo.bar\nforgot.his.name\nname\n";
        assert!(is_public_suffix_from_list("foo.bar", list));
        assert!(is_public_suffix_from_list("a.foo.bar", list));
        assert!(!is_public_suffix_from_list("ex.foo.bar", list));
        assert_eq!(
            registrable_domain_from_list("ex.foo.bar", list),
            Some("ex.foo.bar")
        );
        assert_eq!(
            registrable_domain_from_list("a.forgot.his.name", list),
            Some("a.forgot.his.name")
        );
        assert_eq!(
            registrable_domain_from_list("a.his.name", list),
            Some("his.name")
        );
        assert!(is_public_suffix_from_list("", list));
        assert!(is_public_suffix_from_list("tld", list));
        let long_rule = "a.".repeat(130) + "com";
        assert!(!is_public_suffix_from_list(&long_rule, &long_rule));
        let many_labels = "a.".repeat(255) + "com";
        assert!(!is_public_suffix_from_list(&many_labels, list));
    }
}
