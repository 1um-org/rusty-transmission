use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io;

use serde_json::{Value, json};
use tr_engine::EnvMode;

use crate::oracle::{LaunchOptions, PORT_IMAGE, PRODUCT_IMAGE, REFERENCE_IMAGE, Target};

use super::compare::{Allowance, Comparison, valid_pointer};
use super::{Inputs, Options, Profile, injected, live};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn corpus_and_profiles_are_checked_without_docker() -> TestResult {
    let inputs = Inputs::load()?;
    assert_eq!(inputs.cases.len(), 2955);
    for method in [
        "torrent_remove",
        "torrent_set_location",
        "torrent_rename_path",
        "torrent_reannounce",
        "blocklist_update",
    ] {
        assert!(
            inputs
                .cases
                .iter()
                .any(|c| c.request.get("method").and_then(Value::as_str) == Some(method)),
            "missing corpus method {method}"
        );
    }
    assert!(
        inputs
            .cases
            .iter()
            .any(|c| c.request.pointer("/params/metainfo").is_some())
    );
    assert_eq!(
        inputs
            .cases
            .iter()
            .map(|case| &case.group)
            .collect::<BTreeSet<_>>()
            .len(),
        39
    );
    assert_eq!(inputs.allowlist.historical_count(), 29);
    let options = Options::parse(
        ["--profiles", "strict", "--port"]
            .into_iter()
            .map(OsString::from),
    )?;
    assert_eq!(options.profiles, vec![Profile::Strict]);
    assert!(options.port);
    assert!(Options::parse(["--profiles", "unknown"].into_iter().map(OsString::from)).is_err());
    let error = injected(&inputs)
        .err()
        .ok_or_else(|| io::Error::other("injected diff was accepted"))?;
    assert!(error.to_string().contains("/body/result/fixture"));
    Ok(())
}

#[test]
fn reviewed_pairs_are_exact_and_additional_pointers_are_independent() -> TestResult {
    let mut inputs = Inputs::load()?;
    let rule: Allowance = serde_json::from_value(json!({
        "profile":"compat", "case":"strict-default-blocklist", "pointer":"/body/result/core",
        "reference":{"value":"cpp"}, "product":{"value":"rust"},
        "also":[{"pointer":"/body/result/added", "reference":"absent", "product":{"value":null}}]
    }))?;
    inputs.allowlist.entries = vec![rule];
    let case = inputs
        .cases
        .iter()
        .find(|case| case.case.as_deref() == Some("strict-default-blocklist"))
        .ok_or_else(|| io::Error::other("no reviewed fixture"))?;
    let reference = json!({"body":{"result":{"core":"cpp","a/b~c":0}}});
    let product = json!({"body":{"result":{"core":"rust","added":null,"a/b~c":0}}});
    let mut comparison = Comparison::new(&inputs, Profile::Compat, true);
    comparison.add(case, &reference, &product);
    comparison.finish(true)?;

    let mut comparison = Comparison::new(&inputs, Profile::Compat, true);
    let product = json!({"body":{"result":{"core":"rust","added":null,"a/b~c":1}}});
    comparison.add(case, &reference, &product);
    let error = comparison
        .finish(true)
        .err()
        .ok_or_else(|| io::Error::other("extra path was accepted"))?;
    assert!(error.to_string().contains("/body/result/a~1b~0c"));
    assert!(!error.to_string().contains("/body/result/added"));
    assert!(!valid_pointer("/body/*/core"));
    assert!(!valid_pointer("/body/~2"));
    assert!(valid_pointer("/body/a~1b~0c"));
    let mut comparison = Comparison::new(&inputs, Profile::Compat, true);
    comparison.add(
        case,
        &reference,
        &json!({"body":{"result":{"core":"rust","a/b~c":0}}}),
    );
    let message = comparison
        .finish(true)
        .err()
        .ok_or_else(|| io::Error::other("missing also was accepted"))?;
    assert!(message.to_string().contains("/body/result/core"));
    Ok(())
}

#[test]
fn stale_rules_and_unreviewed_literals_are_rejected() -> TestResult {
    let mut inputs = Inputs::load()?;
    inputs
        .allowlist
        .entries
        .retain(|r| r.case == "strict-default-blocklist");
    let case = inputs
        .cases
        .iter()
        .find(|case| case.case.as_deref() == Some("strict-default-blocklist"))
        .ok_or_else(|| io::Error::other("no reviewed fixture"))?;
    let reference = json!({"body":{"result":{"blocklist_url":"http://www.example.com/blocklist"}}});
    let mut comparison = Comparison::new(&inputs, Profile::Strict, true);
    comparison.add(case, &reference, &reference);
    let failure = comparison
        .finish(true)
        .err()
        .ok_or_else(|| io::Error::other("stale rule was accepted"))?;
    assert!(
        failure
            .to_string()
            .contains("stale rules [\"strict-default-blocklist\"]")
    );
    let product = json!({"body":{"result":{"blocklist_url":"unexpected"}}});
    comparison.add(case, &reference, &product);
    assert!(comparison.finish(true).is_err());
    Ok(())
}

#[test]
fn peer_id_normalisation_preserves_the_prefix_and_value_type() -> TestResult {
    let inputs = Inputs::load()?;
    let case = inputs
        .cases
        .first()
        .ok_or_else(|| io::Error::other("no fixture"))?;
    let compare = |left: Value, right: Value| {
        let mut comparison = Comparison::new(&inputs, Profile::Compat, false);
        comparison.add(case, &left, &right);
        comparison.finish(true)
    };
    let left = json!({"body":{"result":{"peer_id":"-TR4140-0123456789ab","session_id":"left"}}});
    assert!(
        compare(
            left.clone(),
            json!({"body":{"result":{"peer_id":"-TR4140-abcdefghijkl","session_id":"right"}}})
        )
        .is_ok()
    );
    assert!(
        compare(
            left.clone(),
            json!({"body":{"result":{"peer_id":"-TR4150-abcdefghijkl","session_id":"right"}}})
        )
        .is_err()
    );
    assert!(
        compare(
            left.clone(),
            json!({"body":{"result":{"peer_id":"-TR4140-short","session_id":"right"}}})
        )
        .is_err()
    );
    assert!(
        compare(
            left,
            json!({"body":{"result":{"peer_id":"-TR4140-abcdefghijkl","session_id":5}}})
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn docker_arguments_pin_images_platforms_and_loopback() -> TestResult {
    for (target, platform, image) in [
        (Target::Reference, "linux/arm64", REFERENCE_IMAGE),
        (Target::Product, "linux/amd64", PRODUCT_IMAGE),
        (Target::Port, "linux/arm64", PORT_IMAGE),
    ] {
        let options = LaunchOptions {
            network: Some("fixture-net".into()),
            ..LaunchOptions::default()
        };
        let command = live::launch_command(
            target,
            &options,
            "1000:1000",
            platform,
            &EnvMode::Fixed(Default::default()),
        )?;
        let args: Vec<_> = command.get_args().filter_map(|arg| arg.to_str()).collect();
        assert!(args.windows(2).any(|pair| pair == ["--platform", platform]));
        assert!(
            args.windows(2)
                .any(|pair| pair == ["--network", "fixture-net"])
        );
        assert!(
            args.windows(2)
                .any(|pair| pair == ["--publish", "127.0.0.1::9091"])
        );
        assert!(args.contains(&image));
    }
    Ok(())
}

#[test]
fn table_format_normalises_dynamic_columns_by_header_name() -> TestResult {
    let inputs = Inputs::load()?;
    let case = inputs
        .cases
        .first()
        .ok_or_else(|| io::Error::other("no fixture"))?;
    let mut comparison = Comparison::new(&inputs, Profile::Compat, false);
    let left = json!({"body":{"result":{"torrents":[["id","added_date","rate_download","name"],[1,100,0,"a"]]}}});
    let right = json!({"body":{"result":{"torrents":[["id","added_date","rate_download","name"],[1,999,42,"a"]]}}});
    comparison.add(case, &left, &right);
    comparison.finish(true)?;

    let mut mismatch = Comparison::new(&inputs, Profile::Compat, false);
    let bad = json!({"body":{"result":{"torrents":[["id","added_date","rate_download","name"],[2,999,42,"a"]]}}});
    mismatch.add(case, &left, &bad);
    assert!(mismatch.finish(true).is_err());

    let mut isolated = Inputs::load()?;
    isolated
        .allowlist
        .entries
        .retain(|r| r.profile == Profile::Compat && r.case == "diff-34-body-32m");
    let big_body = isolated
        .cases
        .iter()
        .find(|c| c.case.as_deref() == Some("diff-34-body-32m"))
        .ok_or_else(|| io::Error::other("no diff-34-body-32m fixture"))?;
    let mut cmp = Comparison::new(&isolated, Profile::Compat, true);
    cmp.add(
        big_body,
        &json!({"status":200,"headers":{"content-type":"application/json; charset=UTF-8"},"body":{"result":{"seconds_active":1}}}),
        &json!({"status":413,"headers":{},"body":null}),
    );
    cmp.finish(true)?;
    assert_eq!(
        isolated
            .cases
            .iter()
            .find(|c| c.case.as_deref() == Some("diff-68-port-test"))
            .and_then(|c| c.profile),
        Some(Profile::Strict)
    );
    let full = Inputs::load()?;
    let bl_case = full
        .cases
        .iter()
        .find(|c| c.case.as_deref() == Some("strict-blocklist-update"))
        .ok_or_else(|| io::Error::other("missing strict-blocklist-update case"))?;
    assert_eq!(bl_case.profile, None);
    let bl_profiles: Vec<_> = full
        .allowlist
        .entries
        .iter()
        .filter(|r| r.case == "strict-blocklist-update")
        .map(|r| r.profile)
        .collect();
    assert_eq!(bl_profiles, vec![Profile::Strict]);
    Ok(())
}

#[test]
fn group_run_enforces_stale_rules_only_for_executed_cases() -> TestResult {
    let inputs = Inputs::load()?;
    let strict_case = inputs
        .cases
        .iter()
        .find(|c| c.case.as_deref() == Some("diff-72-strict-dht-lock"))
        .ok_or_else(|| io::Error::other("no diff-72 fixture"))?;
    let mut group_cmp = Comparison::new(&inputs, Profile::Strict, true);
    let same = json!({"body":{"result":{}}});
    group_cmp.add(strict_case, &same, &same);
    let err = group_cmp
        .finish(false)
        .err()
        .ok_or_else(|| io::Error::other("group stale rule was accepted"))?;
    assert!(err.to_string().contains("diff-72-strict-dht-lock"));
    assert!(!err.to_string().contains("diff-73-strict-blocklist-lock"));
    Ok(())
}
