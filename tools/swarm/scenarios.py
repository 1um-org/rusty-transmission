"""Scenarios of the Phase 4 swarm (U5: TCP, uTP off on both sides, HTTP tracker). Later units add their own
scenarios here (or in another module imported at the bottom of this file) with the `@scenario` decorator.

A scenario is a function taking the Swarm and returning a list of round results (see swarm.transfer). Build it
from `matrix()`: the roles (seeders, leechers) are daemon names: ref1 ref2 (C++ reference), rs1 rs2 (Rust).
"""
from swarm import MIB, Payload, scenario, transfer

# Payload catalogue: name -> Payload. Add entries here; a scenario picks them by name.
PAYLOADS = {
    # smaller than one piece (default piece size for tiny content is 16 KiB)
    "tiny": lambda: Payload("tiny", [("tiny.bin", 1000)]),
    # exactly 1 MiB, single file
    "one_mib": lambda: Payload("one_mib", [("one_mib.bin", MIB)]),
    # about 62 MiB in six files: odd sizes, a 0-byte file, a 1-byte file, nested directories, spaces and non-ASCII names
    "multi64": lambda: Payload("multi64", [
        ("a/big.bin", 33554431),
        ("a/b/c/mid file.bin", 20000003),
        ("empty.dat", 0),
        ("d/one.bin", 1),
        ("d/e/odd.bin", 9999999),
        ("naïve/ünï.txt", 1234567),
        ("z.bin", 12345),
    ]),
    # uncommon piece sizes: the minimum (16 KiB, about 160 pieces, file boundaries inside pieces) and a large one
    # (8 MiB, two pieces, the second one short)
    "piece16k": lambda: Payload("piece16k", [("p/x.bin", 1500017), ("p/y.bin", 1000003)], piece_kib=16),
    "piece8m": lambda: Payload("piece8m", [("q/x.bin", 7000001), ("q/y.bin", 2437188)], piece_kib=8192),
    # tracker variants (smoke test of the tracker's UDP (BEP 15) and non-compact (BEP 3) answers, see tracker-smoke)
    "udp_1m": lambda: Payload("udp_1m", [("udp_1m.bin", MIB)], tracker="udp://tracker:6969/announce"),
    "noncompact_1m": lambda: Payload("noncompact_1m", [("noncompact_1m.bin", MIB)],
                                     tracker="http://tracker:6969/announce-noncompact"),
}
DEFAULT_PAYLOADS = ["tiny", "one_mib", "multi64", "piece16k", "piece8m"]


def matrix(sw, seeders, leechers, payloads=None, utp=False, seeder_limit_kbps=None, all_seeders_min=None, **kw):
    """Baseline settings on every daemon, then one transfer round per payload. With `all_seeders_min` (bytes) the
    payloads at least that large must deliver pieces from every seeder to every leecher."""
    sw.baseline(utp=utp)
    rounds = []
    for name in payloads or DEFAULT_PAYLOADS:
        spec = PAYLOADS[name]()
        big = all_seeders_min is not None and spec.total >= all_seeders_min
        rounds.append(transfer(sw, spec, seeders, leechers, seeder_limit_kbps=seeder_limit_kbps,
                               require_all_seeders=big, **kw))
    return rounds


@scenario("rs-to-ref", "Rust seeds, reference leeches (TCP, HTTP tracker)")
def rs_to_ref(sw):
    return matrix(sw, ["rs1"], ["ref1"])


@scenario("ref-to-rs", "reference seeds, Rust leeches (TCP, HTTP tracker)")
def ref_to_rs(sw):
    return matrix(sw, ["ref1"], ["rs1"])


@scenario("ref-to-ref", "control: reference seeds, reference leeches")
def ref_to_ref(sw):
    return matrix(sw, ["ref1"], ["ref2"])


@scenario("rs-to-rs", "control: Rust seeds, Rust leeches")
def rs_to_rs(sw):
    return matrix(sw, ["rs1"], ["rs2"])


@scenario("mixed", "one seeder of each kind (rs1, ref1), one leecher of each kind (rs2, ref2); seeders upload-limited so "
                   "that both deliver pieces to both leechers")
def mixed(sw):
    return matrix(sw, ["rs1", "ref1"], ["rs2", "ref2"], seeder_limit_kbps=4000, all_seeders_min=16 * MIB)


# Narrowing scenarios for the F-U5-1 finding (Rust seeder with an upload limit and two leechers panics in
# bandwidth.rs:1011): one seeder with `speed_limit_up`, two leechers of one kind.
@scenario("limit-rs-seed", "narrowing: rs1 seeds with an upload limit (4000 kB/s) to ref1 and ref2")
def limit_rs_seed(sw):
    return matrix(sw, ["rs1"], ["ref1", "ref2"], payloads=["multi64"], seeder_limit_kbps=4000)


@scenario("limit-ref-seed", "narrowing: ref1 seeds with an upload limit (4000 kB/s) to rs1 and rs2")
def limit_ref_seed(sw):
    return matrix(sw, ["ref1"], ["rs1", "rs2"], payloads=["multi64"], seeder_limit_kbps=4000)


@scenario("limit-rs-rs", "narrowing: rs1 seeds with an upload limit (4000 kB/s) to rs2 only")
def limit_rs_rs(sw):
    return matrix(sw, ["rs1"], ["rs2"], payloads=["multi64"], seeder_limit_kbps=4000)


@scenario("limit-rs-rs-light", "narrowing: as limit-rs-rs but the driver polls only progress fields (no rates, no peers)")
def limit_rs_rs_light(sw):
    return matrix(sw, ["rs1"], ["rs2"], payloads=["multi64"], seeder_limit_kbps=4000, light=True)


@scenario("mixed-nolimit", "as mixed but without the seeders' upload limit (works around F-U5-1); both seeders must still deliver "
                            "to both leechers (observed through bytes_to_client sampled every 0.2 s)")
def mixed_nolimit(sw):
    return matrix(sw, ["rs1", "ref1"], ["rs2", "ref2"], all_seeders_min=16 * MIB)


@scenario("tracker-smoke", "smoke test of the tracker itself: 1 MiB over a udp:// announce URL and over the non-compact HTTP "
                           "endpoint, every daemon kind on both sides (not part of the U5 pass list)")
def tracker_smoke(sw):
    return matrix(sw, ["rs1", "ref1"], ["rs2", "ref2"], payloads=["udp_1m", "noncompact_1m"])


@scenario("tracker-smoke-utp", "as tracker-smoke but with uTP enabled on every daemon (the UDP tracker answer is the point)")
def tracker_smoke_utp(sw):
    return matrix(sw, ["rs1", "ref1"], ["rs2", "ref2"], payloads=["udp_1m", "noncompact_1m"], utp=True)

import scen_u7  # noqa: E402,F401 - Phase 4 U7 scenarios (u7-*)
import scen_u8  # noqa: E402,F401 - Phase 4 U8 scenarios (u8-*)
