use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::{fs, process::Command};

use serde_json::Value;

use crate::rules_lines::is_allowed_tracked_path as allowed;

const WAVES: [&str; 10] = ["W0", "W1", "W2", "W3", "W4", "W5", "W6", "W7", "W8", "W9"];
const IMMUT: &str =
    "vendor/|tools/advisory-db/|upstream/|rewrite-plan/|crates/tr-codec/tests/fixtures/";

type Reach<'a> = (HashMap<&'a str, usize>, Vec<u128>, Vec<Vec<usize>>);

macro_rules! req {
    ($c:expr, $($t:tt)*) => { if !$c { return Err(format!($($t)*)); } };
}

pub fn run(root: &Path, through_card: Option<&str>) -> Result<(), String> {
    run_with(root, through_card, [258, 44_940, 32, 65])
}

pub fn card_reached(root: &Path, through: Option<&str>, target: &str) -> Result<bool, String> {
    let v = read_dag(root)?;
    let (idx, anc, _) = reach_map(arr_f(&v, "cards")?)?;
    let &tg = idx.get(target).ok_or("unknown target")?;
    let tid = through
        .map(|id| idx.get(id).copied().ok_or("unknown card"))
        .transpose()?;
    Ok(tid.is_none_or(|ti| ti == tg || anc.get(ti).is_some_and(|m| (m >> tg) & 1 != 0)))
}

fn read_dag(root: &Path) -> Result<Value, String> {
    let raw = fs::read_to_string(root.join("rewrite-plan/05-waves/task-dag.json"))
        .map_err(|e| format!("{e}"))?;
    serde_json::from_str(&raw).map_err(|e| format!("{e}"))
}

fn reach_map(arr: &[Value]) -> Result<Reach<'_>, String> {
    let n = arr.len();
    req!(n <= 128, "too many cards: {n}");
    let (mut idx, mut deps, mut anc) = (HashMap::new(), vec![], vec![0u128; n]);
    for (i, c) in arr.iter().enumerate() {
        let id = str_f(c, "id")?;
        req!(!id.is_empty() && idx.insert(id, i).is_none(), "dup `{id}`");
    }
    for c in arr {
        let mut row = vec![];
        for d in str_vec(c, "depends_on")? {
            row.push(*idx.get(d).ok_or("rule 1: unknown dep")?);
        }
        deps.push(row);
    }
    for _ in 0..n {
        for (i, ds) in deps.iter().enumerate() {
            let add = ds.iter().fold(0u128, |a, &d| {
                a | anc.get(d).copied().unwrap_or(0) | (1 << d)
            });
            if let Some(a) = anc.get_mut(i) {
                *a |= add;
            }
        }
    }
    let acyc = (0..n).all(|i| anc.get(i).is_none_or(|a| (a >> i) & 1 == 0));
    req!(acyc, "rule 1: cycle");
    Ok((idx, anc, deps))
}

fn run_with(root: &Path, thru: Option<&str>, bounds: [u64; 4]) -> Result<(), String> {
    let v = read_dag(root)?;
    let (t, arr, [min_rs, min_loc, exact_nr, exact_cards]) = (
        v.get("totals").ok_or("totals")?,
        arr_f(&v, "cards")?,
        bounds,
    );
    let (Ok(hdr_rs), Ok(hdr_loc)) = (u64_f(t, "rs_files"), u64_f(t, "loc_budget")) else {
        return Err("rule 3: header/totals".into());
    };
    let hdr = u64_f(&v, "schema_version")? == 2
        && str_vec(&v, "waves")? == WAVES
        && hdr_rs >= min_rs
        && hdr_loc >= min_loc
        && u64_f(t, "non_rust_files") == Ok(exact_nr)
        && u64_f(t, "cards") == Ok(exact_cards);
    req!(
        hdr && arr.len() as u64 == exact_cards,
        "rule 3: header/totals"
    );
    let n = arr.len();
    let (idx, anc, deps) = reach_map(arr)?;
    let (mut cards, mut rs, mut nr, mut locs) = (vec![], HashSet::new(), HashSet::new(), 0u64);
    for c in arr {
        let (id, w, ph) = (str_f(c, "id")?, str_f(c, "wave")?, str_f(c, "phase")?);
        let wave = WAVES.iter().position(|&x| x == w).ok_or("bad wave")?;
        req!(matches!(ph, "A" | "B" | "C"), "bad phase `{ph}`");
        let mut ow = HashSet::new();
        for o in arr_f(c, "owns_rs")? {
            let (p, loc) = (str_f(o, "path")?, u64_f(o, "loc")?);
            let ok = p.ends_with(".rs") && !is_excl(p) && (1..=300).contains(&loc) && rs.insert(p);
            req!(ok, "rule 2/3: `{p}` ({loc}L)");
            locs += loc;
            ow.insert(p);
        }
        for p in str_vec(c, "owns_non_rust")? {
            let ok = !p.ends_with(".rs") && !is_excl(p) && allowed(p) && nr.insert(p);
            req!(ok, "rule 2/3: `{p}`");
            ow.insert(p);
        }
        let mods = str_vec(c, "modifies")?;
        req!(!mods.iter().any(|m| ow.contains(m)), "rule 2: self-mod");
        let mut tc = ow.clone();
        tc.extend(mods.iter().copied());
        cards.push((id, wave, ph, mods, ow, tc));
    }
    let ok3 = [rs.len() as u64, locs, nr.len() as u64] == [hdr_rs, hdr_loc, exact_nr];
    req!(ok3, "rule 3: manifest totals");
    for (i, (ds, &(id, w, ph, ..))) in deps.iter().zip(&cards).enumerate() {
        let ok0 = (ph == "A" && ds.is_empty() && id == "W0-A1") || !ds.is_empty();
        req!(ok0, "rule 1: `{id}`");
        for &d in ds {
            let &(_, dw, dp, ..) = cards.get(d).ok_or("idx")?;
            let ok = d != i
                && ((ph == "A" && dw < w && dp == "C")
                    || (ph == "B" && dw == w && dp != "C")
                    || (ph == "C" && (dw == w && dp != "A" || dw < w && dp == "C")));
            req!(ok, "rule 1: edge on {id}");
        }
    }
    let has_anc = |c: usize, a: usize| anc.get(c).is_some_and(|m| (m >> a) & 1 != 0);
    for (i, &(id, _, _, ref mods, _, ref ti)) in cards.iter().enumerate() {
        for &m in mods {
            let ok = (0..n).any(|a| has_anc(i, a) && cards.get(a).is_some_and(|c| c.4.contains(m)));
            req!(ok, "rule 2: {id} modifies `{m}`");
        }
        let disj = ((i + 1)..n).all(|j| {
            has_anc(i, j) || has_anc(j, i) || cards.get(j).is_none_or(|c| ti.is_disjoint(&c.5))
        });
        req!(disj, "rule 2");
    }
    if let Some(id) = thru {
        let ti = *idx.get(id).ok_or("unknown card")?;
        let r4 = cards.iter().enumerate().all(|(i, c)| {
            !(i == ti || has_anc(ti, i)) || c.4.iter().all(|p| root.join(p).is_file())
        });
        req!(r4, "rule 4: missing file for `{id}`");
        if !cards.get(ti).is_some_and(|c| c.1 >= 8 && c.2 == "C") {
            return Ok(());
        }
    }
    let disk = collect_disk(root)?;
    let eq =
        rs.len() + nr.len() == disk.len() && rs.into_iter().chain(nr).all(|p| disk.contains(p));
    req!(eq, "rule 5: disk != manifest");
    Ok(())
}

fn collect_disk(root: &Path) -> Result<HashSet<String>, String> {
    let mut out = HashSet::new();
    if root.join(".git").exists() {
        let mut c = Command::new("git");
        c.arg("-C").arg(root).args(["ls-files", "-z"]);
        let res = c.output().map_err(|e| format!("{e}"))?;
        req!(res.status.success(), "git ls-files failed");
        for raw in res.stdout.split(|b| *b == 0).filter(|r| !r.is_empty()) {
            let p = String::from_utf8_lossy(raw);
            if !is_excl(&p) {
                req!(root.join(p.as_ref()).is_file(), "rule 5");
                out.insert(p.into_owned());
            }
        }
        return Ok(out);
    }
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(cur) = stack.pop() {
        for ent in fs::read_dir(&cur).map_err(|e| format!("{e}"))? {
            let ent = ent.map_err(|e| format!("{e}"))?;
            let ft = ent.file_type().map_err(|e| format!("{e}"))?;
            let (path, nm) = (ent.path(), ent.file_name());
            let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy();
            if ft.is_dir() && nm != ".git" && nm != "target" && !is_excl(&format!("{rel}/")) {
                stack.push(path);
            } else if ft.is_file() && !is_excl(&rel) {
                out.insert(rel.into_owned());
            }
        }
    }
    Ok(out)
}

fn is_excl(p: &str) -> bool {
    p.ends_with(".md") || p == "upstream" || IMMUT.split('|').any(|x| p.starts_with(x))
}
fn arr_f<'a>(v: &'a Value, k: &'static str) -> Result<&'a Vec<Value>, &'static str> {
    v.get(k).and_then(Value::as_array).ok_or(k)
}
fn str_f<'a>(v: &'a Value, k: &'static str) -> Result<&'a str, &'static str> {
    v.get(k).and_then(Value::as_str).ok_or(k)
}
fn u64_f(v: &Value, k: &'static str) -> Result<u64, &'static str> {
    v.get(k).and_then(Value::as_u64).ok_or(k)
}
fn str_vec<'a>(v: &'a Value, k: &'static str) -> Result<Vec<&'a str>, &'static str> {
    arr_f(v, k)?.iter().map(|x| x.as_str().ok_or(k)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Tmp(PathBuf);
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn mk(tot: [u64; 4], spec: &str) -> Result<Tmp, String> {
        let d = std::env::temp_dir().join(format!("xtask_dag_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("rewrite-plan/05-waves")).map_err(|e| format!("{e}"))?;
        let sp = spec.replace('\'', "\"").replace("A0|", "W0-A1|W0|A||");
        let sp = sp.replace("A1;", "W0-A1|W0|A||{\"path\":\"a.rs\",\"loc\":10}||;");
        let mut cs = Vec::new();
        for s in sp.split(';') {
            let mut x = s.split('|');
            let mut n = || x.next().unwrap_or("");
            let (id, w, ph, dep, r, nr, m) = (n(), n(), n(), n(), n(), n(), n());
            cs.push(format!(r#"{{"id":"{id}","wave":"{w}","phase":"{ph}","depends_on":[{dep}],"owns_rs":[{r}],"owns_non_rust":[{nr}],"modifies":[{m}]}}"#));
        }
        let ([a, b, c, e], cs) = (tot, cs.join(","));
        let j = format!(
            r#"{{"schema_version":2,"waves":["W0","W1","W2","W3","W4","W5","W6","W7","W8","W9"],"totals":{{"rs_files":{a},"loc_budget":{b},"non_rust_files":{c},"cards":{e}}},"cards":[{cs}]}}"#
        );
        fs::write(d.join("rewrite-plan/05-waves/task-dag.json"), j).map_err(|e| format!("{e}"))?;
        Ok(Tmp(d))
    }
    fn err_has(res: Result<(), String>, needle: &str) -> Result<(), String> {
        let err = res.err().ok_or_else(|| format!("expected `{needle}`"))?;
        if !err.contains(needle) {
            return Err(format!("expected `{needle}` in `{err}`"));
        }
        Ok(())
    }
    #[test]
    fn real_dag_and_rules() -> Result<(), String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().ok_or("r")?;
        run(root, Some("W0-A1"))?;
        let cr = |a, b| card_reached(root, a, b);
        assert!(cr(Some("W0-B3"), "W0-B3")? && cr(Some("W0-B3"), "W0-A1")? && cr(None, "W0-B4")?);
        assert!(!cr(Some("W0-B3"), "W0-B4")? && cr(Some("W0-B3"), "BAD").is_err());
        assert!(cr(Some("BAD"), "W0-A1").is_err());
        let f = |t, s| assert!(mk(t, s).is_ok_and(|d| run_with(&d.0, Some("W0-A1"), t).is_err()));
        let s3 = "A1;W0-B1|W0|B|'W0-A1'|||'a.rs';W0-B2|W0|B|'W0-A1'|||'a.rs'";
        f([0, 0, 0, 2], "W0-A1|W0|A|'B1'|||;B1|W0|B|'W0-A1'|||");
        f([0, 0, 0, 3], "A0|||;B1|W0|B|'W0-A1'|||;A2|W1|A|'B1'|||");
        f([1, 10, 0, 3], s3);
        f([1, 10, 0, 2], "A1;W0-B1|W0|B|'W0-A1'|||'missing.rs'");
        f([1, 301, 0, 1], "A0|{'path':'a.rs','loc':301}||");
        f([1, 10, 0, 1], "A0|{'path':'vendor/a.rs','loc':10}||");
        f([0, 0, 1, 1], "A0||'bad.sh'|");
        f([0, 0, 2, 1], "A0||'Cargo.toml'|");
        const HDR: &str = "rule 3: header/totals";
        const TOT: &str = "rule 3: manifest totals";
        const A_9: &str = "A0|{'path':'a.rs','loc':9}||";
        const A_10: &str = "A0|{'path':'a.rs','loc':10}||";
        for (tot, spec, bounds, needle) in [
            ([0, 0, 0, 1], "A0|||", [0, 0, 1, 1], HDR),
            ([0, 10, 0, 1], "A0|||", [1, 10, 0, 1], HDR),
            ([1, 9, 0, 1], A_9, [1, 10, 0, 1], HDR),
            ([2, 10, 0, 1], A_10, [1, 10, 0, 1], TOT),
            ([1, 20, 0, 1], A_10, [1, 10, 0, 1], TOT),
        ] {
            let td = mk(tot, spec)?;
            err_has(run_with(&td.0, Some("W0-A1"), bounds), needle)?;
        }
        let grow = mk(
            [2, 20, 0, 1],
            "A0|{'path':'a.rs','loc':10},{'path':'b.rs','loc':10}||",
        )?;
        fs::write(grow.0.join("a.rs"), "").map_err(|e| format!("{e}"))?;
        fs::write(grow.0.join("b.rs"), "").map_err(|e| format!("{e}"))?;
        run_with(&grow.0, Some("W0-A1"), [1, 10, 0, 1])?;
        run_with(&grow.0, None, [1, 10, 0, 1])?;
        let sd = "A1;W0-B1|W0|B|'W0-A1'|||;W0-C1|W0|C|'W0-B1'||'Cargo.toml'|;W8-C1|W8|C|'W0-C1'|||";
        let d = mk([1, 10, 1, 4], sd)?;
        let chk = |c| run_with(&d.0, c, [1, 10, 1, 4]);
        fs::write(d.0.join("a.rs"), "").map_err(|e| format!("{e}"))?;
        chk(Some("W0-A1"))?;
        assert!(chk(Some("W0-C1")).is_err() && chk(Some("W8-C1")).is_err() && chk(None).is_err());
        fs::write(d.0.join("Cargo.toml"), "").map_err(|e| format!("{e}"))?;
        chk(Some("W8-C1"))?;
        fs::write(d.0.join("extra.rs"), "").map_err(|e| format!("{e}"))?;
        assert!(chk(Some("W8-C1")).is_err() && chk(None).is_err());
        Ok(())
    }
}
