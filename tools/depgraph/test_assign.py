#!/usr/bin/env python3
"""Order-dependence check for depgraph.assign() (HK12-B25).

Run: python3 -I tools/depgraph/test_assign.py
Builds tiny graphs by hand (fixtures in tools/depgraph/fixtures/*.json) and checks that the test
waves do not depend on the order of the module names. Stdlib only; exits 1 on any mismatch.
"""
import itertools
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import depgraph  # noqa: E402

FIX = os.path.join(os.path.dirname(os.path.abspath(__file__)), "fixtures")


def run_case(case, order):
    mods = {}
    for n, spec in case["modules"].items():
        m = depgraph.Mod("crates/x/src/%s.rs" % n)
        m.is_test = spec["test"]
        mods[n] = m
    plan = {n: spec["wave"] for n, spec in case["modules"].items() if not spec["test"]}
    edges = {n: set(spec["deps"]) for n, spec in case["modules"].items()}
    names = list(order)
    ncomps = [[n] for n in names]
    ncid = {n: i for i, n in enumerate(names)}
    ncdeps = {i: set() for i in range(len(names))}
    nlevel = {i: 0 for i in range(len(names))}
    dep_of = {n: sorted(edges[n]) for n in names}
    # the strict graph is fed to assign() with singleton components, as graph() does for an acyclic set
    w = depgraph.assign(dep_of, ncomps, ncid, ncdeps, nlevel, plan, names, mods)
    return w


def main():
    bad = 0
    for fn in sorted(os.listdir(FIX)):
        if not fn.endswith(".json"):
            continue
        case = json.load(open(os.path.join(FIX, fn)))
        names = sorted(case["modules"])
        results = {}
        for order in itertools.permutations(names):
            results.setdefault(json.dumps(run_case(case, order), sort_keys=True), order)
        got = json.loads(next(iter(results)))
        ok_order = len(results) == 1
        ok_expect = all(got[n] == v for n, v in case["expect"].items())
        status = "ok" if (ok_order and ok_expect) else "FAIL"
        if status != "ok":
            bad += 1
        print("%s %s: distinct results over %d orders = %d; expected waves %s; got %s" % (
            status, fn, len(list(itertools.permutations(names))), len(results),
            case["expect"], {n: got[n] for n in case["expect"]}))
    if bad:
        sys.exit(1)


if __name__ == "__main__":
    main()
