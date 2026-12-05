//! Exact ordered test names and the fixture topology for each round.

use super::rates::Limit;

type Pair = (&'static [Node], &'static [Node]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Node {
    Product1,
    Product2,
    Reference1,
    Reference2,
}
use Node::{Product1 as P1, Product2 as P2, Reference1 as R1, Reference2 as R2};

impl Node {
    pub(super) fn service(self) -> &'static str {
        match self {
            P1 => "product-1",
            P2 => "product-2",
            R1 => "reference-1",
            R2 => "reference-2",
        }
    }

    pub(super) fn ip(self, subnet: u8) -> String {
        let host = match self {
            P1 => 20,
            P2 => 21,
            R1 => 30,
            R2 => 31,
        };
        format!("10.202.{subnet}.{host}")
    }

    pub(super) fn reference(self) -> bool {
        matches!(self, R1 | R2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Core,
    Limit,
    Light,
    Udp,
    Utp,
    Magnet,
    Encryption,
    SeedDial,
    Transport,
    Trackers,
    Pex,
    Webseed,
    Lpd,
    Dht,
    DhtDaemons,
    Move,
    Rename,
    Verify,
    Remove,
    Queue,
    QueueVerify,
    SpeedDown,
    SpeedUp,
    Watch,
    Blocklist,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Case {
    pub name: &'static str,
    pub kind: Kind,
    pub seeders: &'static [Node],
    pub leechers: &'static [Node],
}

const PRODUCT_REF: Pair = (&[P1], &[R1]);
const REF_PRODUCT: Pair = (&[R1], &[P1]);
const REF_REF: Pair = (&[R1], &[R2]);
const PRODUCT_PRODUCT: Pair = (&[P1], &[P2]);
const MIXED: Pair = (&[P1, R1], &[P2, R2]);

const fn case(name: &'static str, kind: Kind, (seeders, leechers): Pair) -> Case {
    Case {
        name,
        kind,
        seeders,
        leechers,
    }
}

pub(super) const CASES: [Case; 52] = {
    use Kind::*;
    [
        case("rs-to-ref", Core, PRODUCT_REF),
        case("ref-to-rs", Core, REF_PRODUCT),
        case("ref-to-ref", Core, REF_REF),
        case("rs-to-rs", Core, PRODUCT_PRODUCT),
        case("mixed", Limit, MIXED),
        case("limit-rs-seed", Limit, (&[P1], &[R1, R2])),
        case("limit-ref-seed", Limit, (&[R1], &[P1, P2])),
        case("limit-rs-rs", Limit, PRODUCT_PRODUCT),
        case("limit-rs-rs-light", Light, PRODUCT_PRODUCT),
        case("mixed-nolimit", Core, MIXED),
        case("tracker-smoke", Udp, MIXED),
        case("tracker-smoke-utp", Utp, MIXED),
        case("u7-magnet-rs-to-ref", Magnet, PRODUCT_REF),
        case("u7-magnet-ref-to-rs", Magnet, REF_PRODUCT),
        case("u7-magnet-ref-to-ref", Magnet, REF_REF),
        case("u7-magnet-rs-to-rs", Magnet, PRODUCT_PRODUCT),
        case("u7-enc-mixed", Encryption, MIXED),
        case("u7-enc-control", Encryption, MIXED),
        case("u7-enc-mixed-seeddial", SeedDial, MIXED),
        case("u7-enc-control-seeddial", SeedDial, MIXED),
        case("u7-transport-mixed", Transport, MIXED),
        case("u7-transport-control", Transport, MIXED),
        case("u7-trk-rs-to-ref", Trackers, PRODUCT_REF),
        case("u7-trk-ref-to-rs", Trackers, REF_PRODUCT),
        case("u7-trk-ref-to-ref", Trackers, REF_REF),
        case("u7-trk-rs-to-rs", Trackers, PRODUCT_PRODUCT),
        case("u7-pex-rs-sends", Pex, (&[R1], &[P1, R2])),
        case("u7-pex-rs-receives", Pex, (&[R1], &[R2, P1])),
        case("u7-pex-rs-found", Pex, (&[P1], &[R1, R2])),
        case("u7-pex-ref-sends-rs-found", Pex, (&[P1], &[R1, P2])),
        case("u7-ws-rs", Webseed, REF_PRODUCT),
        case("u7-ws-ref", Webseed, PRODUCT_REF),
        case("u7-ws-control", Webseed, MIXED),
        case("u7-lpd-rs-to-ref", Lpd, PRODUCT_REF),
        case("u7-lpd-ref-to-rs", Lpd, REF_PRODUCT),
        case("u7-lpd-ref-to-ref", Lpd, REF_REF),
        case("u7-lpd-rs-to-rs", Lpd, PRODUCT_PRODUCT),
        case("u7-dht-rs-to-ref", Dht, PRODUCT_REF),
        case("u7-dht-ref-to-rs", Dht, REF_PRODUCT),
        case("u7-dht-ref-to-ref", Dht, REF_REF),
        case("u7-dht-rs-to-rs", Dht, PRODUCT_PRODUCT),
        case("u7-dht-daemons-only", DhtDaemons, MIXED),
        case("u8-move", Move, (&[R2], &[P1, R1])),
        case("u8-rename", Rename, (&[R2], &[P1, R1])),
        case("u8-verify", Verify, (&[R2], &[P1, R1])),
        case("u8-remove", Remove, (&[R2], &[P1, R1])),
        case("u8-queue", Queue, (&[R2], &[P1, R1])),
        case("u8-queue-verify-race", QueueVerify, (&[R2], &[P1, R1])),
        case("u8-speed-down", SpeedDown, (&[R2], &[P1, R1])),
        case("u8-speed-up", SpeedUp, (&[P1, R1], &[R2])),
        case("u8-watch", Watch, (&[R2], &[P1, R1])),
        case("u8-blocklist", Blocklist, (&[R2], &[P1, R1])),
    ]
};

#[derive(Clone, Copy, Debug)]
pub(super) struct Round {
    pub seeders: &'static [Node],
    pub leechers: &'static [Node],
    pub trace: Trace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Trace {
    Payload(Payload),
    HttpNoncompact,
    Udp,
    FaultedUdp,
    Magnet,
    Webseed(bool),
    Encryption {
        seeder: &'static str,
        leecher: &'static str,
        seed_dials: bool,
    },
    Transport {
        seeder: &'static [&'static str],
        leecher: &'static [&'static str],
    },
    Limit(Limit),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Payload {
    Tiny,
    One,
    Multi,
    Piece16,
    Piece8,
    Rate,
}

impl Case {
    pub(super) fn rounds(self) -> Vec<Round> {
        use Kind::*;
        let payload = |size| Trace::Payload(size);
        let matrix: &[Trace] = match self.kind {
            Core => &[
                payload(Payload::Tiny),
                payload(Payload::One),
                payload(Payload::Multi),
                payload(Payload::Piece16),
                payload(Payload::Piece8),
            ],
            Limit | Light => &[payload(Payload::Multi)],
            Udp | Utp => &[Trace::Udp, Trace::HttpNoncompact, Trace::FaultedUdp],
            Magnet => &[Trace::Magnet],
            Pex => &[payload(Payload::Piece8)],
            Trackers => &[payload(Payload::One), Trace::HttpNoncompact, Trace::Udp],
            Webseed => &[Trace::Webseed(false), Trace::Webseed(true)],
            SpeedDown | SpeedUp => return super::rates::rounds(self.kind),
            Encryption | SeedDial | Transport => return self.cells(),
            _ => &[payload(Payload::One)],
        };
        matrix
            .iter()
            .map(|&trace| Round {
                seeders: self.seeders,
                leechers: self.leechers,
                trace,
            })
            .collect()
    }

    fn cells(self) -> Vec<Round> {
        let mut rounds = Vec::new();
        let pairs = if self.name.contains("control") {
            [PRODUCT_PRODUCT, REF_REF]
        } else {
            [PRODUCT_REF, (&[R2], &[P2])]
        };
        for (seeders, leechers) in pairs {
            if self.kind == Kind::Transport {
                let modes: [&[&str]; 3] = [&["tcp"], &["utp"], &["utp", "tcp"]];
                for seeder in modes {
                    for leecher in modes {
                        rounds.push(Round {
                            seeders,
                            leechers,
                            trace: Trace::Transport { seeder, leecher },
                        });
                    }
                }
            } else {
                let modes = ["required", "preferred", "allowed"];
                for seeder in modes {
                    for leecher in modes {
                        rounds.push(Round {
                            seeders,
                            leechers,
                            trace: Trace::Encryption {
                                seeder,
                                leecher,
                                seed_dials: self.kind == Kind::SeedDial,
                            },
                        });
                    }
                }
            }
        }
        rounds
    }
}
