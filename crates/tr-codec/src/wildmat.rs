//! Iterative, bounded-time shell wildcard matching (`?`, `*`, `\`, `[...]`).

/// Returns `true` if `text` matches the shell wildcard `pattern`.
pub fn matches(text: &str, pattern: &str) -> bool {
    matches_bytes(text.as_bytes(), pattern.as_bytes())
}

/// Returns `true` if byte slice `text` matches the wildcard `pattern`.
pub fn matches_bytes(text: &[u8], pattern: &[u8]) -> bool {
    matches!(match_bytes_inner(text, pattern), Some(true))
}

fn match_bytes_inner(text: &[u8], pattern: &[u8]) -> Option<bool> {
    if pattern == b"*" {
        return Some(true);
    }
    let (mut ti, mut pi) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    loop {
        let Some(&pbyte) = pattern.get(pi) else {
            if ti == text.len() {
                return Some(true);
            }
            (ti, pi) = advance_star(&mut star, text.len())?;
            continue;
        };
        if ti == text.len() && pbyte != b'*' {
            return Some(false);
        }
        if pbyte == b'*' {
            while pattern.get(pi) == Some(&b'*') {
                pi = pi.checked_add(1)?;
            }
            if pi == pattern.len() {
                return Some(true);
            }
            star = Some((ti, pi));
            continue;
        }
        let &tbyte = text.get(ti)?;
        let (matched, next_pi) = step_atom(tbyte, pattern, pi)?;
        if matched {
            ti = ti.checked_add(1)?;
            pi = next_pi;
        } else {
            (ti, pi) = advance_star(&mut star, text.len())?;
        }
    }
}

fn advance_star(star: &mut Option<(usize, usize)>, text_len: usize) -> Option<(usize, usize)> {
    let (st, sp) = (*star)?;
    if st >= text_len {
        return None;
    }
    let next_st = st.checked_add(1)?;
    *star = Some((next_st, sp));
    Some((next_st, sp))
}

fn step_atom(tbyte: u8, pattern: &[u8], pi: usize) -> Option<(bool, usize)> {
    let &pbyte = pattern.get(pi)?;
    match pbyte {
        b'?' => Some((true, pi.checked_add(1)?)),
        b'\\' => {
            let esc = pi.checked_add(1)?;
            let &lit = pattern.get(esc)?;
            Some((tbyte == lit, esc.checked_add(1)?))
        }
        b'[' => match_class(tbyte, pattern, pi),
        lit => Some((tbyte == lit, pi.checked_add(1)?)),
    }
}

fn match_class(tbyte: u8, pattern: &[u8], start: usize) -> Option<(bool, usize)> {
    let after_open = start.checked_add(1)?;
    let reverse = pattern.get(after_open) == Some(&b'^');
    let mut j = if reverse {
        after_open.checked_add(1)?
    } else {
        after_open
    };
    let (ch, mut last, mut matched) = (u16::from(tbyte), 0o400_u16, false);
    while let Some(&c) = pattern.get(j) {
        if c == b']' {
            return Some((matched != reverse, j.checked_add(1)?));
        }
        if c == b'-' {
            let next = j.checked_add(1)?;
            let &hi = pattern.get(next)?;
            if hi == b']' {
                return Some(((matched || tbyte == b'-') != reverse, next.checked_add(1)?));
            }
            let hi16 = u16::from(hi);
            matched |= ch >= last && ch <= hi16;
            last = hi16;
            j = next.checked_add(1)?;
        } else {
            matched |= tbyte == c;
            last = u16::from(c);
            j = j.checked_add(1)?;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{matches, matches_bytes};

    #[test]
    fn wildmat_parity_and_abort() {
        assert!(matches("", "") && matches("anything", "*") && matches("abc", "a?c"));
        assert!(matches("a*c", "a\\*c") && matches("m", "[a-z]") && matches("5", "[^a-z]"));
        assert!(matches("-", "[a-]") && matches("b", "[-a-c]"));
        assert!(!matches("a", "a\\") && !matches("5", "[a-z]") && !matches("a", "[-a]"));
        assert!(!matches("-", "[-a]") && !matches("a", "[a-") && !matches("a", "[a"));
        assert!(matches_bytes(&[0xff], &[b'[', 0x80, b'-', 0xff, b']']));
        let pat = "-*-*-*-*-*-*-12-*-*-*-m-*-*-*";
        assert!(matches(
            "-adobe-courier-bold-o-normal--12-120-75-75-m-70-iso8859-1",
            pat
        ));
        assert!(!matches(
            "-adobe-courier-bold-o-normal--12-120-75-75-X-70-iso8859-1",
            pat
        ));
        assert!(!matches(&format!("abc{}", "x".repeat(50_000)), "*a*b*c*d"));
    }
}
