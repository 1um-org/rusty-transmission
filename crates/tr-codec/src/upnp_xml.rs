use crate::CodecError;

pub const MAX_URL_LEN: usize = 127;
pub const MAX_REPLY_NAME_LEN: usize = 63;
pub const MAX_XML_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IgdService {
    pub service_type: String,
    pub control_url: String,
    pub event_sub_url: String,
    pub scpd_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IgdDescription {
    pub url_base: String,
    pub presentation_url: String,
    pub cif: IgdService,
    pub first: IgdService,
    pub second: IgdService,
    pub ipv6_fc: IgdService,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SoapReply {
    pub entries: Vec<(String, String)>,
    pub port_listing: Option<String>,
}

impl SoapReply {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.entries
            .iter()
            .rfind(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

pub fn parse_igd(xml: &[u8]) -> Result<IgdDescription, CodecError> {
    if xml.len() > MAX_XML_BYTES {
        return Err(CodecError::TooLarge { max: MAX_XML_BYTES });
    }
    let (mut desc, mut cur_elt, mut tmp) = (
        IgdDescription::default(),
        String::new(),
        IgdService::default(),
    );
    scan_xml(xml, |ev| match ev {
        XmlEvent::Start(name) => {
            cur_elt = lossy_trunc(name, MAX_URL_LEN);
            if name == b"service" {
                tmp = IgdService::default();
            }
        }
        XmlEvent::End(b"service") => {
            let st = tmp.service_type.as_str();
            if st.starts_with("urn:schemas-upnp-org:service:WANCommonInterfaceConfig:") {
                desc.cif = tmp.clone();
            } else if st.starts_with("urn:schemas-upnp-org:service:WANIPv6FirewallControl:") {
                desc.ipv6_fc = tmp.clone();
            } else if st.starts_with("urn:schemas-upnp-org:service:WANIPConnection:")
                || st.starts_with("urn:schemas-upnp-org:service:WANPPPConnection:")
            {
                if desc.first.service_type.is_empty() {
                    desc.first = tmp.clone();
                } else {
                    desc.second = tmp.clone();
                }
            }
        }
        XmlEvent::End(_) => {}
        XmlEvent::Data(d) => match cur_elt.as_str() {
            "URLBase" => desc.url_base = lossy_trunc(d, MAX_URL_LEN),
            "presentationURL" => desc.presentation_url = lossy_trunc(d, MAX_URL_LEN),
            "serviceType" => tmp.service_type = lossy_trunc(d, MAX_URL_LEN),
            "controlURL" => tmp.control_url = lossy_trunc(d, MAX_URL_LEN),
            "eventSubURL" => tmp.event_sub_url = lossy_trunc(d, MAX_URL_LEN),
            "SCPDURL" => tmp.scpd_url = lossy_trunc(d, MAX_URL_LEN),
            _ => {}
        },
    });
    Ok(desc)
}

pub fn parse_soap_reply(xml: &[u8]) -> Result<SoapReply, CodecError> {
    if xml.len() > MAX_XML_BYTES {
        return Err(CodecError::TooLarge { max: MAX_XML_BYTES });
    }
    let (mut reply, mut cur_elt, mut top_elt) = (SoapReply::default(), String::new(), false);
    let mut cur_data: Option<String> = None;
    scan_xml(xml, |ev| match ev {
        XmlEvent::Start(name) => {
            cur_elt = lossy_trunc(name, MAX_REPLY_NAME_LEN);
            top_elt = true;
            cur_data = None;
        }
        XmlEvent::Data(d) => {
            let text = String::from_utf8_lossy(d).into_owned();
            if cur_elt == "NewPortListing" {
                reply.port_listing = Some(text);
            } else {
                cur_data = Some(text);
            }
        }
        XmlEvent::End(_) => {
            if top_elt && cur_elt != "NewPortListing" && reply.entries.len() < 4096 {
                reply
                    .entries
                    .push((cur_elt.clone(), cur_data.take().unwrap_or_default()));
            }
            top_elt = false;
            cur_data = None;
        }
    });
    Ok(reply)
}

enum XmlEvent<'a> {
    Start(&'a [u8]),
    End(&'a [u8]),
    Data(&'a [u8]),
}

fn scan_xml(xml: &[u8], mut on_event: impl FnMut(XmlEvent<'_>)) {
    let mut pos = 0usize;
    while let Some(rel) = find_byte(xml, pos, b'<') {
        pos += rel;
        let Some(rest) = xml.get(pos..) else { break };
        if rest.starts_with(b"<!--") {
            let Some(end) = find_seq(xml, pos + 4, b"-->") else {
                break;
            };
            pos += 4 + end + 3;
            continue;
        }
        if rest.starts_with(b"<?") {
            let Some(end) = find_byte(xml, pos + 2, b'>') else {
                break;
            };
            pos += 2 + end + 1;
            continue;
        }
        if rest.starts_with(b"</") {
            pos += 2;
            let Some(end) = find_byte(xml, pos, b'>') else {
                break;
            };
            let raw = xml.get(pos..pos + end).unwrap_or(&[]);
            pos += end + 1;
            let name = match raw.iter().rposition(|&b| b == b':') {
                Some(i) => raw.get(i + 1..).unwrap_or(&[]),
                None => raw,
            };
            on_event(XmlEvent::End(trim_end_ws(name)));
            continue;
        }
        pos += 1;
        let mut name_start = pos;
        while let Some(&b) = xml.get(pos) {
            if is_ws(b) || b == b'>' || b == b'/' {
                break;
            }
            if b == b':' {
                name_start = pos + 1;
            }
            pos += 1;
        }
        let name = xml.get(name_start..pos).unwrap_or(&[]);
        if !name.is_empty() {
            on_event(XmlEvent::Start(name));
        }
        let Some(self_close) = skip_attrs(xml, &mut pos) else {
            break;
        };
        if self_close {
            pos += if xml.get(pos + 1) == Some(&b'>') {
                2
            } else {
                1
            };
            if !name.is_empty() {
                on_event(XmlEvent::End(name));
            }
            continue;
        }
        pos += 1;
        if name.is_empty() {
            continue;
        }
        let data_start = pos;
        while xml.get(pos).is_some_and(|&b| is_ws(b)) {
            pos += 1;
        }
        if xml.get(pos..).is_some_and(|s| s.starts_with(b"<![CDATA[")) {
            pos += 9;
            let Some(end) = find_seq(xml, pos, b"]]>") else {
                break;
            };
            let cdata = xml.get(pos..pos + end).unwrap_or(&[]);
            if !cdata.is_empty() {
                on_event(XmlEvent::Data(cdata));
            }
            pos += end + 3;
            let Some(next_lt) = find_byte(xml, pos, b'<') else {
                break;
            };
            pos += next_lt;
        } else {
            let Some(next_lt) = find_byte(xml, pos, b'<') else {
                break;
            };
            pos += next_lt;
            if pos > data_start
                && xml.get(pos..).is_some_and(|s| s.starts_with(b"</"))
                && let Some(data) = xml.get(data_start..pos)
            {
                on_event(XmlEvent::Data(data));
            }
        }
    }
}

fn skip_attrs(xml: &[u8], pos: &mut usize) -> Option<bool> {
    let mut quote: Option<u8> = None;
    while let Some(&b) = xml.get(*pos) {
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
        } else if b == b'\'' || b == b'"' {
            quote = Some(b);
        } else if b == b'>' || b == b'/' {
            return Some(b == b'/');
        }
        *pos += 1;
    }
    None
}

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

fn trim_end_ws(mut s: &[u8]) -> &[u8] {
    while let Some((&last, rest)) = s.split_last() {
        if !is_ws(last) {
            break;
        }
        s = rest;
    }
    s
}

fn find_byte(xml: &[u8], pos: usize, byte: u8) -> Option<usize> {
    xml.get(pos..)?.iter().position(|&b| b == byte)
}

fn find_seq(xml: &[u8], pos: usize, seq: &[u8]) -> Option<usize> {
    xml.get(pos..)?.windows(seq.len()).position(|w| w == seq)
}

fn lossy_trunc(bytes: &[u8], max: usize) -> String {
    String::from_utf8_lossy(bytes.get(..max).unwrap_or(bytes)).into_owned()
}
