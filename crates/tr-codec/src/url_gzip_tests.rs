use crate::CodecError;
use crate::crypto::Xoshiro256;
use crate::gzip::{
    MAX_BLOCKLIST_BODY, MAX_HTTP_BODY, crc32_ieee, decode_blocklist, decode_capped, decode_http,
    encode,
};
use crate::upnp_xml::{MAX_URL_LEN, MAX_XML_BYTES, parse_igd, parse_soap_reply};
use crate::url::{
    Url, is_valid, is_valid_tracker, parse_tracker, percent_decode, percent_encode, query_entries,
    tracker_log_name,
};

fn e_str(e: CodecError) -> String {
    e.to_string()
}

#[test]
fn url_parse_and_sitename_parity() -> Result<(), String> {
    let cases = [
        ("http://1", "1", 80),
        ("http://www.some-tracker.org/some/path", "some-tracker", 80),
        ("https://www.example.co.uk:8080/p", "example", 8080),
        ("http://some-tracker.co.uk/p", "some-tracker", 80),
        ("https://127.0.0.1:8080/p", "127.0.0.1", 8080),
    ];
    for (raw, site, port) in cases {
        let u = Url::parse(raw).map_err(e_str)?;
        assert_eq!((u.sitename.as_str(), u.port), (site, port));
    }
    let u3 = Url::parse("http://www.t.org:8080/a/b?k=v&f=b#frag").map_err(e_str)?;
    assert_eq!(
        (&*u3.scheme, &*u3.host, &*u3.sitename, u3.port),
        ("http", "www.t.org", "t", 8080)
    );
    assert_eq!(
        (&*u3.path, &*u3.query, &*u3.fragment),
        ("/a/b", "k=v&f=b", "frag")
    );
    let v6 = "2001:0db8:11a3:09d7:1f34:8a2e:07a0:765d";
    let br_host = format!("[{v6}]");
    let v6_br = Url::parse(&format!("http://{br_host}:8080/announce")).map_err(e_str)?;
    assert_eq!(
        (&*v6_br.sitename, &*v6_br.host_wo_brackets, v6_br.port),
        (&*br_host, v6, 8080)
    );
    assert_eq!(
        Url::parse(&format!("http://{br_host}/a"))
            .map_err(e_str)?
            .port,
        80
    );
    let v6_raw = Url::parse(&format!("http://{v6}/a")).map_err(e_str)?;
    assert_eq!((&*v6_raw.host_wo_brackets, v6_raw.port), (v6, 80));

    let quirk = Url::parse("http://example.com:80abc/p").map_err(e_str)?;
    assert_eq!((quirk.port, &*quirk.path), (80, "/p"));
    let bads = [
        "http://e.com:invalid/p",
        "http://e.com:/p",
        "http://e.com:0/p",
        "http://e.com:-1/p",
        "http://e.com:65536/p",
        "http://user:pw@e.com/a",
    ];
    for bad in bads {
        assert!(Url::parse(bad).is_err());
    }
    let mag = Url::parse("magnet:?xt=urn:btih:14ffe5dd23188fd5cb53a1d47f1289db70abf31e&dn=u 1")
        .map_err(e_str)?;
    assert_eq!((&*mag.scheme, mag.port), ("magnet", 0));
    assert_eq!(
        Url::parse(" \thttp://e.com/a\r\n ").map_err(e_str)?.full,
        "http://e.com/a"
    );
    for ok in ["http://e.com/a", "https://e.com/a", "udp://e.com:80/a"] {
        assert!(is_valid(ok) && is_valid_tracker(ok) && parse_tracker(ok).is_ok());
    }
    let tr = Url::parse_tracker("http://tracker.example.com:80/announce").map_err(e_str)?;
    assert_eq!(tr.sitename, "example");
    assert_eq!(Url::parse(&tr.full), Ok(tr));
    for non_tr in ["ftp://e.com/a", "sftp://e.com/a"] {
        assert!(is_valid(non_tr) && !is_valid_tracker(non_tr) && parse_tracker(non_tr).is_err());
    }
    for inv in [
        "http://\u{1F600}.e",
        "com",
        "",
        "://x",
        "zzz://x",
        "hello world",
    ] {
        assert!(!is_valid(inv) && !is_valid_tracker(inv));
    }
    assert_eq!(
        query_entries("a=1&b=two&c=si&d_no&e=&f&g=gee"),
        [
            ("a", "1"),
            ("b", "two"),
            ("c", "si"),
            ("d_no", ""),
            ("e", ""),
            ("f", ""),
            ("g", "gee")
        ]
    );
    assert!(query_entries("").is_empty());
    let dec_cases: &[(&str, &[u8])] = &[
        ("%-2", b"%-2"),
        ("%6 1", b"%6 1"),
        ("%6", b"%6"),
        ("%6%a", b"%6%a"),
        ("%61 ", b"a "),
        ("%61", b"a"),
        ("%FF%00%ff", &[0xFF, 0x00, 0xFF]),
        ("%FG", b"%FG"),
        ("https%3A%2F%2Fe.com%2Fa%20b", b"https://e.com/a b"),
    ];
    for &(enc, dec) in dec_cases {
        assert_eq!(percent_decode(enc), dec);
    }
    assert_eq!(percent_encode(b"a b/c?d=1&~", false), "a%20b/c?d=1&~");
    assert_eq!(
        percent_encode(b"a b/c?d=1&~", true),
        "a%20b%2Fc%3Fd%3D1%26~"
    );

    let mut rng = Xoshiro256::from_seed(0x5552_4c5f_5445_5354);
    for _ in 0..2000 {
        let len = usize::from((rng.next_u64() % 96) as u8);
        let mut buf = vec![0u8; len];
        rng.fill_bytes(&mut buf);
        let lossy = String::from_utf8_lossy(&buf);
        let _ = Url::parse(&lossy);
        let logged = tracker_log_name(&lossy);
        assert!(!logged.contains('\r') && !logged.contains('\n'));
        if let Ok(valid_s) = core::str::from_utf8(&buf) {
            let _ = (Url::parse(valid_s), tracker_log_name(valid_s));
        }
    }
    Ok(())
}

#[test]
fn tracker_log_name_redaction_and_diff29() {
    assert_eq!(
        tracker_log_name("https://tracker.co.uk:8443/announce?passkey=secret#frag"),
        "https://tracker.co.uk:8443"
    );
    assert_eq!(
        tracker_log_name("http://[::1]:6969/announce?pk=1"),
        "http://[::1]:6969"
    );
    let with_pw = tracker_log_name("http://alice:s3cr3t@tracker.org:8080/announce?passkey=xyz#h");
    assert_eq!(with_pw, "http://tracker.org:8080");
    for s in ["alice", "s3cr3t", "passkey", "xyz", "#h"] {
        assert!(!with_pw.contains(s));
    }
    let user_only = tracker_log_name("http://alice@tracker.org:8080/announce?passkey=xyz");
    assert_eq!(user_only, "http://tracker.org:8080");
    assert!(!user_only.contains("alice") && !user_only.contains("passkey"));
    let ctrl = tracker_log_name("http://bad host\r\n/announce?passkey=secret#frag");
    assert!(!ctrl.contains('\r') && !ctrl.contains('\n') && !ctrl.contains("passkey"));
    for r in [
        "not a url?passkey=secret",
        "http://?passkey=secret",
        "magnet:?xt=urn:btih:abc",
    ] {
        assert_eq!(tracker_log_name(r), "<redacted-url>");
    }
}

#[test]
fn gzip_crc32_headers_caps_and_errors() -> Result<(), String> {
    assert_eq!((MAX_HTTP_BODY, MAX_BLOCKLIST_BODY), (64 << 20, 256 << 20));
    assert_eq!(
        (crc32_ieee(b"123456789"), crc32_ieee(b"")),
        (0xCBF4_3926, 0)
    );
    let big = b"tr-gzip-repeat-block-0123456789!".repeat(2048);
    for payload in [b"".as_slice(), b"short-payload".as_slice(), big.as_slice()] {
        let gz = encode(payload);
        assert_eq!(
            gz.get(..10),
            Some([0x1F, 0x8B, 8, 0, 0, 0, 0, 0, 0, 0xFF].as_slice())
        );
        assert_eq!(decode_capped(&gz, payload.len()).map_err(e_str)?, payload);
        assert_eq!(decode_http(&gz).map_err(e_str)?.as_slice(), payload);
        assert_eq!(decode_blocklist(&gz).map_err(e_str)?.as_slice(), payload);
    }
    let gz_short = encode(b"header-flags");
    let tail = gz_short
        .get(10..)
        .ok_or_else(|| "missing gzip tail".to_owned())?;
    let mut custom = vec![0x1F, 0x8B, 8, 0x1E, 0, 0, 0, 0, 0, 0xFF, 2, 0, 0xAA, 0xBB];
    custom.extend_from_slice(b"name.txt\0comment\0\x12\x34");
    custom.extend_from_slice(tail);
    custom.extend_from_slice(b"trailing");
    assert_eq!(decode_capped(&custom, 32).map_err(e_str)?, b"header-flags");
    let bad_offsets = [
        (3usize, 0x20u8),
        (gz_short.len() - 8, 1),
        (gz_short.len() - 1, 1),
    ];
    for (idx, mask) in bad_offsets {
        let mut mutated = gz_short.clone();
        if let Some(b) = mutated.get_mut(idx) {
            *b ^= mask;
        }
        assert!(matches!(
            decode_capped(&mutated, 32),
            Err(CodecError::Invalid(_))
        ));
    }
    assert!(matches!(
        decode_blocklist(b"plain-text-blocklist\n"),
        Err(CodecError::Invalid(_))
    ));
    let exact = b"exact-cap-bytes";
    let gz_cap = encode(exact);
    assert_eq!(decode_capped(&gz_cap, exact.len()).map_err(e_str)?, exact);
    let over = decode_capped(&gz_cap, exact.len() - 1);
    assert_eq!(
        over,
        Err(CodecError::TooLarge {
            max: exact.len() - 1
        })
    );
    Ok(())
}

#[test]
fn upnp_xml_igd_and_soap_parity() -> Result<(), String> {
    let igd_xml = concat!(
        "<!-- WAG200G --><ns:root><ns:URLBase>http://192.168.1.1:5000</ns:URLBase>",
        "<presentationURL>http://192.168.1.1/</presentationURL>",
        "<service><serviceType>urn:schemas-upnp-org:service:WANCommonInterfaceConfig:1</serviceType>",
        "<controlURL>/ctl/CIf</controlURL><eventSubURL>/evt/CIf</eventSubURL><SCPDURL>/cif.xml</SCPDURL></service>",
        "<service><serviceType>urn:schemas-upnp-org:service:WANPPPConnection:1</serviceType>",
        "<controlURL>/ctl/PPP</controlURL><eventSubURL>/evt/PPP</eventSubURL><SCPDURL>/ppp.xml</SCPDURL></service>",
        "<service><serviceType>urn:schemas-upnp-org:service:WANIPConnection:1</serviceType><controlURL>/ctl/IP</controlURL></service>",
        "<service><serviceType>urn:schemas-upnp-org:service:WANIPv6FirewallControl:1</serviceType>",
        "<controlURL><![CDATA[/ctl/IPv6FC]]></controlURL></service></ns:root>",
    );
    let d = parse_igd(igd_xml.as_bytes()).map_err(e_str)?;
    assert_eq!(
        (&*d.url_base, &*d.presentation_url),
        ("http://192.168.1.1:5000", "http://192.168.1.1/")
    );
    assert_eq!(
        (&*d.cif.control_url, &*d.cif.event_sub_url, &*d.cif.scpd_url),
        ("/ctl/CIf", "/evt/CIf", "/cif.xml")
    );
    assert_eq!(
        (
            &*d.first.control_url,
            &*d.second.control_url,
            &*d.ipv6_fc.control_url
        ),
        ("/ctl/PPP", "/ctl/IP", "/ctl/IPv6FC")
    );

    let trunc = format!(
        "<root><URLBase>http://example.com/{}</URLBase></root>",
        "a".repeat(150)
    );
    assert_eq!(
        parse_igd(trunc.as_bytes()).map_err(e_str)?.url_base.len(),
        MAX_URL_LEN
    );

    let soap = concat!(
        "<s:Envelope><s:Body><u:Resp><NewExternalIPAddress>1.2.3.4</NewExternalIPAddress>",
        "<Dup>first</Dup><Dup>second</Dup>< >ignored</><NewPortListing><![CDATA[<PortMappingEntry/>]]></NewPortListing>",
        "</u:Resp></s:Body></s:Envelope>",
    );
    let reply = parse_soap_reply(soap.as_bytes()).map_err(e_str)?;
    assert_eq!(
        (reply.get("NewExternalIPAddress"), reply.get("Dup")),
        (Some("1.2.3.4"), Some("second"))
    );
    assert_eq!(reply.port_listing.as_deref(), Some("<PortMappingEntry/>"));

    let mut rng = Xoshiro256::from_seed(0x5550_4e50_584d_4c31);
    for _ in 0..500 {
        let mut buf = vec![0u8; usize::from((rng.next_u64() % 256) as u8)];
        rng.fill_bytes(&mut buf);
        assert!(parse_igd(&buf).is_ok() && parse_soap_reply(&buf).is_ok());
    }
    let over = vec![b' '; MAX_XML_BYTES + 1];
    assert_eq!(
        parse_igd(&over),
        Err(CodecError::TooLarge { max: MAX_XML_BYTES })
    );
    assert_eq!(
        parse_soap_reply(&over),
        Err(CodecError::TooLarge { max: MAX_XML_BYTES })
    );
    Ok(())
}
