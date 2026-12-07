#![no_main]
#![forbid(unsafe_code)]

use arbitrary::{Arbitrary, Unstructured};
use libfuzzer_sys::fuzz_target;
use tr_codec::psl::{
    is_public_suffix, is_public_suffix_from_list, registrable_domain, registrable_domain_from_list,
};
use tr_codec::tzif::LocalZone;
use tr_codec::tzif_posix::PosixTz;
use tr_codec::upnp_xml::{parse_igd, parse_soap_reply, MAX_URL_LEN};
use tr_codec::url::{
    is_valid, is_valid_tracker, percent_decode, percent_encode, tracker_log_name, Url,
};
use tr_codec::wildmat;

#[derive(Arbitrary)]
struct Sample<'a> {
    tag: u16,
    timestamp: i32,
    offset_hours: i8,
    port: u16,
    choose_ipv6: bool,
    data: &'a [u8],
}

fuzz_target!(|bytes: &[u8]| {
    let run_psl = bytes.first().is_some_and(|byte| byte & 63 == 0);
    check_raw(bytes, run_psl);
    let Ok(input) = Sample::arbitrary(&mut Unstructured::new(bytes)) else {
        return;
    };
    let label = format!("node{}", input.tag);
    check_wildmat(&label, input.tag % 10);
    check_timezone(input.timestamp, input.offset_hours);
    if run_psl {
        check_psl(&label);
    }
    check_xml(input.tag, input.port.max(1));
    check_url(input.port.max(1), input.choose_ipv6, input.data, run_psl);
});

fn check_wildmat(label: &str, digit: u16) {
    let text = format!("{label}-capture{digit}?.txt");
    let pattern = format!("{label}*[0-9]\\?.txt");
    require(wildmat::matches(&text, &pattern));
    require(wildmat::matches_bytes(text.as_bytes(), pattern.as_bytes()));
    require(!wildmat::matches(&text, &format!("{label}*[a-z]\\?.txt")));
    require(!wildmat::matches(&text, &format!("{label}*[")));
}

fn check_timezone(transition: i32, hours: i8) {
    let hours = i32::from(hours) % 13;
    let offset = hours * 3600;
    let bytes = one_transition(transition, offset);
    let Ok(zone) = LocalZone::from_tzif(&bytes) else {
        std::process::abort();
    };
    let timestamp = i64::from(transition);
    require(zone.offset_at(timestamp - 1) == (offset, false));
    require(zone.offset_at(timestamp) == (offset + 3600, true));
    let date = zone.local_parts(timestamp);
    require(date.gmtoff_secs == offset + 3600 && date.is_dst);
    require(date.second < 60 && date.minute < 60 && date.hour < 24);

    let spec = format!("TST{:+}", -hours);
    let Ok(posix) = PosixTz::parse(&spec) else {
        std::process::abort();
    };
    require(posix.offset_at(timestamp) == (offset, false));
    require(LocalZone::resolve(Some(&spec), Some(&bytes)).offset_at(timestamp) == (offset, false));
}

fn one_transition(transition: i32, offset: i32) -> Vec<u8> {
    let mut data = b"TZif\0".to_vec();
    data.extend([0; 15]);
    for count in [0_u32, 0, 0, 1, 2, 8] {
        data.extend(count.to_be_bytes());
    }
    data.extend(transition.to_be_bytes());
    data.push(1);
    data.extend(offset.to_be_bytes());
    data.extend([0, 0]);
    data.extend((offset + 3600).to_be_bytes());
    data.extend([1, 4]);
    data.extend_from_slice(b"STD\0DST\0");
    data
}

fn check_psl(label: &str) {
    for suffix in ["co.uk", "github.io"] {
        let site = format!("{label}.{suffix}");
        let host = format!("www.{site}");
        require(is_public_suffix(suffix));
        require(registrable_domain(&host) == Some(site.as_str()));
    }
    let wildcard = "fixture\n*.fixture\n!city.fixture\n";
    let host = format!("{label}.city.fixture");
    require(registrable_domain_from_list(&host, wildcard) == Some("city.fixture"));
}

fn check_xml(tag: u16, port: u16) {
    let control = format!("/{}", "c".repeat(usize::from(tag) % 160));
    let service_type = "urn:schemas-upnp-org:service:WANIPConnection:1";
    let document = format!(
        "<root><device><service><serviceType>{service_type}</serviceType>\
         <controlURL>{control}</controlURL></service></device></root>"
    );
    let expected_path = control.get(..control.len().min(MAX_URL_LEN));
    require(parse_igd(document.as_bytes()).is_ok_and(|description| {
        description.first.service_type == service_type
            && Some(description.first.control_url.as_str()) == expected_path
    }));

    let entry = port.to_string();
    let soap = format!(
        "<s:Envelope><s:Body><NewExternalPort>{entry}</NewExternalPort></s:Body></s:Envelope>"
    );
    require(
        parse_soap_reply(soap.as_bytes())
            .is_ok_and(|reply| reply.get("NewExternalPort") == Some(entry.as_str())),
    );
}

fn check_url(port: u16, ipv6: bool, data: &[u8], run_psl: bool) {
    let host = if ipv6 {
        "[2001:db8::1]"
    } else {
        "tracker.example.com"
    };
    let data = data.get(..data.len().min(256)).unwrap_or_default();
    let query_value = percent_encode(data, true);
    require(percent_decode(&query_value) == data);
    if run_psl {
        let text = format!("https://{host}:{port}/announce?name={query_value}&mode=1#preview");
        let Ok(url) = Url::parse_tracker(&text) else {
            std::process::abort();
        };
        let _ = std::hint::black_box(tracker_log_name(&text));
        require(is_valid_tracker(&text));
        require(Url::parse(&url.full) == Ok(url.clone()));
        require(url.host == host && url.port == port && url.path == "/announce");
        require(url.fragment == "preview");
        require(url.query_entries() == [("name", query_value.as_str()), ("mode", "1")]);
    }
}

fn check_raw(bytes: &[u8], run_psl: bool) {
    let bytes = bytes.get(..bytes.len().min(65_536)).unwrap_or_default();
    let short = bytes.get(..bytes.len().min(1024)).unwrap_or_default();
    if let Some((text, pattern)) = short.split_at_checked(short.len() / 2) {
        let _ = std::hint::black_box(wildmat::matches_bytes(text, pattern));
        let _ = std::hint::black_box(wildmat::matches(
            &String::from_utf8_lossy(text),
            &String::from_utf8_lossy(pattern),
        ));
    }
    let text = String::from_utf8_lossy(short);
    let url_slice = short.get(1..).unwrap_or_default();
    let url_text = String::from_utf8_lossy(url_slice);
    let _ = std::hint::black_box(LocalZone::from_tzif(bytes));
    let _ = std::hint::black_box(PosixTz::parse(&text));
    const FIXTURE: &str = "fixture\n*.fixture\n!city.fixture\n";
    let _ = std::hint::black_box(is_public_suffix_from_list(&text, FIXTURE));
    let _ = std::hint::black_box(registrable_domain_from_list(&text, FIXTURE));
    let _ = std::hint::black_box(Url::parse(&url_text));
    let _ = std::hint::black_box(tracker_log_name(&url_text));

    let xml = String::from_utf8_lossy(bytes);
    let _ = std::hint::black_box(parse_igd(xml.as_bytes()));
    let _ = std::hint::black_box(parse_soap_reply(xml.as_bytes()));

    if run_psl {
        let _ = std::hint::black_box(is_public_suffix(&url_text));
        let _ = std::hint::black_box(registrable_domain(&url_text));
        let _ = std::hint::black_box(Url::parse_tracker(&url_text));
        let _ = std::hint::black_box(is_valid(&url_text));
        let _ = std::hint::black_box(is_valid_tracker(&url_text));
    }
}

fn require(valid: bool) {
    if !valid {
        std::process::abort();
    }
}
