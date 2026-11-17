#!/usr/bin/env python3
"""Prints the payload bytes of the soak catalog for SOAK_NTORRENTS (default 40), computed from driver.py's make_catalog
(HK-13 disk preflight of scripts/soak.sh). driver.py is not imported (it opens /soak/driver.log and needs the container
paths); its make_catalog is extracted with ast and run against a stub Payload, so the catalog stays defined in one place."""
import ast
import os
import random
import sys

src = os.path.join(os.path.dirname(os.path.abspath(__file__)), "driver.py")
tree = ast.parse(open(src).read())
fn = next(n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name == "make_catalog")


class Payload:
    def __init__(self, name, files, piece_kib=None, tracker=None):
        self.name, self.files = name, files
        self.total = sum(s for _, s in files)


class S:
    ANNOUNCE = "http://tracker:6969/announce"
    Payload = Payload


ns = {"random": random, "MIB": 1024 * 1024, "S": S}
exec(compile(ast.Module([fn], []), src, "exec"), ns)
n = int(sys.argv[1]) if len(sys.argv) > 1 else int(os.environ.get("SOAK_NTORRENTS", "40"))
print(sum(p.total for p in ns["make_catalog"](n)))
