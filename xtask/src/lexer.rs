#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    Ident(String),
    ColonColon,
    LBrace,
    RBrace,
    Semi,
    Comma,
    Star,
    Pound,
    LBracket,
    RBracket,
    Other(char),
}

pub fn strip_comments_and_strings(src: &str) -> String {
    let (b, mut out, mut i, mut prev) = (src.as_bytes(), String::new(), 0, false);
    while let Some(&c) = b.get(i) {
        if let Some(end) = skip_lit(src, i, c, prev) {
            for &x in b.get(i..end).unwrap_or(&[]) {
                out.push(if x == b'\n' { '\n' } else { ' ' });
            }
            i = end;
            prev = false;
        } else {
            let ch = src.get(i..).and_then(|s| s.chars().next()).unwrap_or(' ');
            out.push(ch);
            i += ch.len_utf8();
            prev = is_id(ch, false);
        }
    }
    out
}

fn skip_lit(src: &str, mut i: usize, c: u8, prev: bool) -> Option<usize> {
    let b = src.as_bytes();
    let b2 = b.get(i..i + 2);
    if b2 == Some(b"//") {
        while b.get(i).is_some_and(|&x| x != b'\n') {
            i += 1;
        }
        return Some(i);
    }
    if b2 == Some(b"/*") {
        let (mut d, mut k) = (1usize, i + 2);
        while d > 0 && k < b.len() {
            match b.get(k..k + 2) {
                Some(b"/*") => d += 1,
                Some(b"*/") => d -= 1,
                _ => {
                    k += 1;
                    continue;
                }
            }
            k += 2;
        }
        return Some(k);
    }
    if !prev && (c == b'r' || matches!(b2, Some(b"br" | b"cr"))) {
        let p = if c == b'r' { 1 } else { 2 };
        if let Some(tail) = b.get(i + p..) {
            let h = tail.iter().take_while(|&&x| x == b'#').count();
            if tail.get(h) == Some(&b'"') {
                i += p + h + 1;
                while let Some(&x) = b.get(i) {
                    let t = b.get(i + 1..i + 1 + h);
                    if x == b'"' && t.is_some_and(|s| s.iter().all(|&y| y == b'#')) {
                        i += 1 + h;
                        break;
                    }
                    i += 1;
                }
                return Some(i);
            }
        }
    }
    if c == b'"' || (!prev && matches!(b2, Some(b"b\"" | b"c\""))) {
        i += if c == b'"' { 1 } else { 2 };
        while let Some(&x) = b.get(i) {
            i += 1 + usize::from(x == b'\\' && i + 1 < b.len());
            if x == b'"' {
                break;
            }
        }
        return Some(i);
    }
    let is_byte = !prev && b2 == Some(b"b'");
    let q = i + usize::from(is_byte);
    if b.get(q) != Some(&b'\'') {
        return None;
    }
    let ch = src.get(q + 1..)?.chars().next()?;
    if ch != '\\' {
        let ok = !is_byte || ch.is_ascii();
        let after = q + 1 + ch.len_utf8();
        return (ok && ch != '\'' && ch != '\n' && b.get(after) == Some(&b'\''))
            .then_some(after + 1);
    }
    let tail = (*b.get(q + 2)? != b'\n').then(|| b.get(q + 3..))??;
    tail.split(|&x| x == b'\n')
        .next()?
        .iter()
        .position(|&x| x == b'\'')
        .map(|k| q + 4 + k)
}

pub fn tokenize(stripped: &str) -> Vec<Tok> {
    use Tok::*;
    let (mut toks, mut pos) = (Vec::new(), 0usize);
    let syms = [LBrace, RBrace, Semi, Comma, Star, Pound, LBracket, RBracket];
    while let Some(rest) = stripped.get(pos..) {
        let Some(ch) = rest.chars().next() else { break };
        if ch.is_whitespace() {
            pos += ch.len_utf8();
        } else if rest.starts_with("::") {
            toks.push(ColonColon);
            pos += 2;
        } else if is_id(ch, true) {
            let start = pos;
            let r2 = rest.get(2..).and_then(|s| s.chars().next());
            if rest.starts_with("r#") && r2.is_some_and(|c| is_id(c, true)) {
                pos += 2;
            }
            let id0 = pos;
            while let Some(c) = stripped.get(pos..).and_then(|s| s.chars().next()) {
                if !is_id(c, pos == id0) {
                    break;
                }
                pos += c.len_utf8();
            }
            toks.push(Ident(stripped.get(start..pos).unwrap_or("").to_owned()));
        } else {
            let t = "{};,*#[]".find(ch).and_then(|k| syms.get(k).cloned());
            toks.push(t.unwrap_or(Other(ch)));
            pos += ch.len_utf8();
        }
    }
    toks
}

fn norm_id(s: &str) -> &str {
    s.strip_prefix("r#").unwrap_or(s)
}

#[cfg(test)]
pub fn extract_paths(src: &str) -> Vec<String> {
    extract_paths_and_aliases(src).0
}

pub fn extract_paths_and_aliases(src: &str) -> (Vec<String>, Vec<String>) {
    use Tok::*;
    let toks = tokenize(&strip_comments_and_strings(src));
    let (mut out, mut aliases, mut i) = (Vec::new(), Vec::new(), 0usize);
    let kw = |t: Option<&Tok>, k: &str| matches!(t, Some(Ident(s)) if s == k);
    while let Some(tok) = toks.get(i) {
        if kw(Some(tok), "extern") && kw(toks.get(i + 1), "crate") {
            if let Some(Ident(raw)) = toks.get(i + 2) {
                let n = norm_id(raw);
                if n != "self" {
                    out.push(n.to_owned());
                }
                if kw(toks.get(i + 3), "as")
                    && let Some(Ident(a)) = toks.get(i + 4)
                {
                    if norm_id(a) != "_" && n != "self" {
                        aliases.push(n.to_owned());
                    }
                    i += 5;
                    continue;
                }
            }
            i += 3;
        } else if kw(Some(tok), "use") && toks.get(i + 1) != Some(&Other('<')) {
            i += 1;
            parse_use(&toks, &mut i, "", &mut out, &mut aliases);
            while toks.get(i).is_some_and(|t| *t != Semi) {
                i += 1;
            }
            i += usize::from(toks.get(i) == Some(&Semi));
        } else if let Ident(first) = tok
            && toks.get(i + 1) == Some(&ColonColon)
        {
            let (mut path, mut j) = (norm_id(first).to_owned(), i + 1);
            while let (Some(ColonColon), Some(Ident(s))) = (toks.get(j), toks.get(j + 1)) {
                path.push_str("::");
                path.push_str(norm_id(s));
                j += 2;
            }
            if j > i + 1 {
                out.push(path);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    (out, aliases)
}

fn parse_use(
    toks: &[Tok],
    i: &mut usize,
    prefix: &str,
    out: &mut Vec<String>,
    aliases: &mut Vec<String>,
) {
    use Tok::*;
    let mut cur = prefix.to_owned();
    loop {
        match toks.get(*i) {
            Some(ColonColon) => *i += 1,
            Some(Ident(raw_id)) => {
                *i += 1;
                let id = norm_id(raw_id);
                if id != "self" || cur.is_empty() {
                    if !cur.is_empty() {
                        cur.push_str("::");
                    }
                    cur.push_str(id);
                }
                if matches!(toks.get(*i), Some(Ident(k)) if k == "as") {
                    *i += 1;
                    if let Some(Ident(a)) = toks.get(*i) {
                        if norm_id(a) != "_" && !cur.is_empty() {
                            aliases.push(cur.clone());
                        }
                        *i += 1;
                    }
                    break;
                }
            }
            Some(LBrace) => {
                *i += 1;
                while toks.get(*i).is_some_and(|t| *t != RBrace) {
                    let prev = *i;
                    parse_use(toks, i, &cur, out, aliases);
                    if *i == prev || toks.get(*i) == Some(&Comma) {
                        *i += 1;
                    }
                }
                *i += usize::from(toks.get(*i) == Some(&RBrace));
                return;
            }
            Some(Star) => {
                *i += 1;
                if !cur.is_empty() {
                    cur.push_str("::*");
                }
                break;
            }
            _ => break,
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
}

fn is_id(c: char, f: bool) -> bool {
    c == '_' || (f && c.is_alphabetic()) || (!f && c.is_alphanumeric())
}
