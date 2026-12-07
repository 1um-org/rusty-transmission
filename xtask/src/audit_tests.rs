use super::*;

#[test]
fn manifest_and_metadata_checks() -> Result<(), String> {
    let ok = "[dependencies]\nserde=\"1\"\ntokio={features=[\"rt\"]}\n\
        [target.'cfg(unix)'.dependencies]\nnix=\"0.31\"\n[dependencies.j]\npackage=\"serde_json\"\n";
    assert!(check_manifest_str("ok", ok).is_ok());
    let bads = "[dependencies]\nchrono=\"0.4\"|[dependencies]\ntokio={features=[\"rt-multi-thread\"]}\
        |[dependencies]\ntokio={features=[\"full\"]}\
        |[dependencies]\nalt={path=\"../package-x\",\"package\"=\"chrono\"}\
        |[dependencies.tokio]\nfeatures=[\"rt-multi-thread\"]|\
        [workspace.dependencies.tokio]\nfeatures=[\"rt-multi-thread\"]|\
        [features]\nmt=[\"tokio/rt-multi-thread\"]|\
        [features]\nmt=[\"tokio/full\"]";
    for b in bads.split('|') {
        assert!(check_manifest_str("bad", b).is_err(), "{b}");
    }
    assert_eq!(
        inline_table_pkg("{path=\"../package-dir\", \"package\"=\"serde_json\"}"),
        Some("serde_json")
    );
    let jv = |s: &str| check_metadata_json(&serde_json::from_str(s).map_err(se)?, "x");
    let j = |nm: &str, lnk: &str, k: &str| {
        let s = format!(
            r#"{{"packages":[{{"id":"a","name":"tr-engine"}},{{"id":"d","name":"{nm}","source":"r","links":{lnk},"manifest_path":"/v/{nm}/C"}}],"workspace_members":["a"],"resolve":{{"nodes":[{{"id":"a","deps":[{{"pkg":"d","dep_kinds":[{{"kind":{k}}}]}}]}}]}}}}"#
        );
        jv(&s)
    };
    assert!(j("serde", "null", "null")?.contains(Path::new("/v/serde")));
    assert!(j("ring", "null", "\"dev\"")?.is_empty());
    assert!(j("cc", "null", "\"build\"").is_err() && j("foo-sys", "null", "null").is_err());
    assert!(j("windows-sys", "null", "null").is_err() && j("foo", "\"ssl\"", "null").is_err());
    let unreach = r#"{"packages":[{"id":"a","name":"tr-engine"},{"id":"z","name":"ring","source":"r"}],"workspace_members":["a"],"resolve":{"nodes":[{"id":"a","deps":[]},{"id":"z","deps":[]}]}}"#;
    assert!(jv(unreach)?.is_empty());
    let opt = |f: &str| {
        let s = format!(
            r#"{{"packages":[{{"id":"a","name":"tr-engine","dependencies":[{{"name":"ring","kind":null,"optional":true}}],"features":{{"alloc":["ring?/alloc"],"ring":["dep:ring"],"tls":["dep:ring"],"sub":["ring/std"]}}}},{{"id":"d","name":"ring","source":"r"}}],"workspace_members":["a"],"resolve":{{"nodes":[{{"id":"a","features":["{f}"],"deps":[{{"pkg":"d","dep_kinds":[{{"kind":null}}]}}]}}]}}}}"#
        );
        jv(&s)
    };
    assert!(opt("alloc")?.is_empty());
    assert!(opt("ring").is_err() && opt("tls").is_err() && opt("sub").is_err());
    let tokio_mt = r#"{"packages":[{"id":"a","name":"tr-engine"},{"id":"t","name":"tokio","source":"r"}],"workspace_members":["a"],"resolve":{"nodes":[{"id":"a","deps":[{"pkg":"t","dep_kinds":[{"kind":null}]}]},{"id":"t","features":["rt","rt-multi-thread"],"deps":[]}]}}"#;
    assert!(
        jv(tokio_mt)
            .err()
            .is_some_and(|e| e.contains("rt-multi-thread"))
    );
    let tokio_ok = tokio_mt.replace(",\"rt-multi-thread\"", "");
    assert!(jv(&tokio_ok).is_ok());
    Ok(())
}

#[test]
fn dep_cap_vendor_unsafe_and_deny() -> Result<(), String> {
    let jv = |s: &str| check_metadata_json(&serde_json::from_str(s).map_err(se)?, "x");
    let (mut ps, mut ds) = (r#"{"id":"a","name":"tr-engine"}"#.to_owned(), String::new());
    for i in 0..69 {
        ps += &format!(r#",{{"id":"d{i}","name":"d{i}","source":"r"}}"#);
        let c = if i > 0 { "," } else { "" };
        if i == 68 {
            let s = format!(
                r#"{{"packages":[{ps}],"workspace_members":["a"],"resolve":{{"nodes":[{{"id":"a","deps":[{ds}]}}]}}}}"#
            );
            assert!(jv(&s).is_ok());
        }
        ds += &format!(r#"{c}{{"pkg":"d{i}","dep_kinds":[{{"kind":null}}]}}"#);
    }
    let s = format!(
        r#"{{"packages":[{ps}],"workspace_members":["a"],"resolve":{{"nodes":[{{"id":"a","deps":[{ds}]}}]}}}}"#
    );
    assert!(jv(&s).is_err());
    let lk = "[[package]]\nname = \"windows-sys\"\nversion = \"0.59.0\"\n";
    assert_eq!(inventory_lock_windows_sys(lk), ["0.59.0"]);
    let tmp = mktmp()?;
    let files = "ok/src|// unsafe\n/* unsafe */\nlet s = \"/*\";\nlet unsafe_var = 1;\nunsafe { }\n\
        @inactive/src|unsafe {}\n@ok/tests|unsafe {}\n";
    for x in files.split('@') {
        if let Some((d, b)) = x.split_once('|') {
            fs::create_dir_all(tmp.0.join(d)).map_err(se)?;
            fs::write(tmp.0.join(d).join("lib.rs"), b).map_err(se)?;
        }
    }
    let dirs = HashSet::from([tmp.0.join("ok"), tmp.0.join("missing")]);
    assert_eq!(count_vendor_unsafe(&dirs)?, 1);
    let rw = rewrite_deny_db_path("db-path = \"x\"\n", Path::new("C:\\tmp\\d"))?;
    assert_eq!(rw, "db-path = \"C:\\\\tmp\\\\d\"\n");
    Ok(())
}
