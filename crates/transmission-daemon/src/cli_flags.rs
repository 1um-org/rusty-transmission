//! The upstream option table and longest-match lookup.

use super::Mode;

#[derive(Clone, Copy)]
pub(super) enum Effect {
    Text(&'static str, Option<&'static str>),
    Bool(&'static str, bool),
    Number(&'static str, Number),
    Level,
    FixedInt(&'static str, u8),
    FixedText(&'static str, &'static str),
    Transports,
    Utp(bool),
    Mode(Mode),
    Config,
    Logfile,
    Foreground,
    Privacy,
    PrivateFetch,
    AnyFetch,
    Scripts,
}

#[derive(Clone, Copy)]
pub(super) enum Number {
    Port,
    Count,
    Ratio,
}

pub(super) struct Flag(
    pub(super) &'static str,
    pub(super) &'static str,
    pub(super) Effect,
);

impl Flag {
    pub(super) fn requires_arg(&self) -> bool {
        matches!(
            self.2,
            Effect::Text(..)
                | Effect::Number(..)
                | Effect::Level
                | Effect::Transports
                | Effect::Config
                | Effect::Logfile
                | Effect::Privacy
        )
    }

    pub(super) fn permits_bool(&self) -> bool {
        matches!(
            self.2,
            Effect::PrivateFetch | Effect::AnyFetch | Effect::Scripts
        )
    }
}

use Effect::{
    AnyFetch, Bool, Config, FixedInt, FixedText, Foreground, Level, Logfile, Number as Numeric,
    Privacy, PrivateFetch, Scripts, Text, Transports, Utp,
};
use Number::{Count, Port, Ratio};

pub(super) const FLAGS: [Flag; 51] = [
    Flag(
        "a",
        "allowed",
        Text("rpc_whitelist", Some("rpc_whitelist_enabled")),
    ),
    Flag("b", "blocklist", Bool("blocklist_enabled", true)),
    Flag("B", "no-blocklist", Bool("blocklist_enabled", false)),
    Flag(
        "c",
        "watch-dir",
        Text("watch_dir", Some("watch_dir_enabled")),
    ),
    Flag("C", "no-watch-dir", Bool("watch_dir_enabled", false)),
    Flag(
        "",
        "incomplete-dir",
        Text("incomplete_dir", Some("incomplete_dir_enabled")),
    ),
    Flag(
        "",
        "no-incomplete-dir",
        Bool("incomplete_dir_enabled", false),
    ),
    Flag("d", "dump-settings", Effect::Mode(Mode::DumpSettings)),
    Flag("", "default-trackers", Text("default_trackers", None)),
    Flag("e", "logfile", Logfile),
    Flag("f", "foreground", Foreground),
    Flag("g", "config-dir", Config),
    Flag("p", "port", Numeric("rpc_port", Port)),
    Flag("t", "auth", Bool("rpc_authentication_required", true)),
    Flag("T", "no-auth", Bool("rpc_authentication_required", false)),
    Flag("u", "username", Text("rpc_username", None)),
    Flag("v", "password", Text("rpc_password", None)),
    Flag("V", "version", Effect::Mode(Mode::Version)),
    Flag("", "log-level", Level),
    Flag("", "log-error", FixedInt("message_level", 2)),
    Flag("", "log-info", FixedInt("message_level", 4)),
    Flag("", "log-debug", FixedInt("message_level", 5)),
    Flag("w", "download-dir", Text("download_dir", None)),
    Flag("", "paused", Bool("start_paused", true)),
    Flag("o", "dht", Bool("dht_enabled", true)),
    Flag("O", "no-dht", Bool("dht_enabled", false)),
    Flag("y", "lpd", Bool("lpd_enabled", true)),
    Flag("Y", "no-lpd", Bool("lpd_enabled", false)),
    Flag("", "preferred-transports", Transports),
    Flag("", "utp", Utp(true)),
    Flag("", "no-utp", Utp(false)),
    Flag("P", "peerport", Numeric("peer_port", Port)),
    Flag("m", "portmap", Bool("port_forwarding_enabled", true)),
    Flag("M", "no-portmap", Bool("port_forwarding_enabled", false)),
    Flag("L", "peerlimit-global", Numeric("peer_limit_global", Count)),
    Flag(
        "l",
        "peerlimit-torrent",
        Numeric("peer_limit_per_torrent", Count),
    ),
    Flag(
        "er",
        "encryption-required",
        FixedText("encryption", "required"),
    ),
    Flag(
        "ep",
        "encryption-preferred",
        FixedText("encryption", "preferred"),
    ),
    Flag(
        "et",
        "encryption-tolerated",
        FixedText("encryption", "allowed"),
    ),
    Flag("i", "bind-address-ipv4", Text("bind_address_ipv4", None)),
    Flag("I", "bind-address-ipv6", Text("bind_address_ipv6", None)),
    Flag("r", "rpc-bind-address", Text("rpc_bind_address", None)),
    Flag("gsr", "global-seedratio", Numeric("ratio_limit", Ratio)),
    Flag(
        "GSR",
        "no-global-seedratio",
        Bool("ratio_limit_enabled", false),
    ),
    Flag(
        "seq",
        "sequential-download",
        Bool("sequential_download", true),
    ),
    Flag(
        "SEQ",
        "no-sequential-download",
        Bool("sequential_download", false),
    ),
    Flag("x", "pid-file", Text("pidfile", None)),
    Flag("", "privacy-profile", Privacy),
    Flag("", "allow-private-fetch", PrivateFetch),
    Flag("", "allow-any-fetch-target", AnyFetch),
    Flag("", "allow-scripts", Scripts),
];

pub(super) fn find_flag(input: &str) -> Option<(&'static Flag, Option<&str>)> {
    if let Some(long) = input.strip_prefix("--") {
        let (name, attached) = long
            .split_once('=')
            .map_or((long, None), |(name, arg)| (name, Some(arg)));
        let flag = FLAGS.iter().find(|flag| flag.1 == name)?;
        return (attached.is_none() || flag.requires_arg() || flag.permits_bool())
            .then_some((flag, attached));
    }
    let short = input.strip_prefix('-')?;
    FLAGS
        .iter()
        .filter_map(|flag| {
            if flag.0.is_empty() {
                return None;
            }
            let rest = short.strip_prefix(flag.0)?;
            (rest.is_empty() || flag.requires_arg()).then_some((
                flag,
                (!rest.is_empty()).then(|| rest.strip_prefix('=').unwrap_or(rest)),
            ))
        })
        .max_by_key(|(flag, _)| flag.0.len())
}
