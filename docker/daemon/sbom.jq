# CycloneDX 1.5 SBOM for the daemon image, generated offline (HK-16, D-5070). Two uses, chosen by the input shape:
#
#  builder stage: input = `cargo metadata --offline --locked --format-version 1 --filter-platform <host>` output,
#    --rawfile locks <file> = one line per Cargo.lock package with a checksum: "<name> <version> <source> <sha256>"
#    -> a BOM with the normal (non-build, non-dev) dependency closure of the packages `daemon` and `utils`.
#  runtime stage: input = that BOM, --rawfile debs <file> = one line per installed Debian package: "<name>\t<version>\t<arch>"
#    -> the same BOM with those packages appended.
#
# Deterministic: only fields taken from the inputs, in input order; no timestamp, no random serial number.
# Components are keyed by Cargo package id (bom-ref), never by name (the same crate can appear in two versions).
# A package without a license field gets no `licenses` entry; nothing is invented.

def bom: { bomFormat: "CycloneDX", specVersion: "1.5", version: 1 };

# SPDX expression from Cargo's license field; legacy "MIT/Apache-2.0" (no spaces) becomes "MIT OR Apache-2.0".
def spdx: if (test(" ") | not) and test("/") then gsub("/"; " OR ") else . end;

def rust_bom:
  . as $m
  | ($ARGS.named.locks | split("\n") | map(select(length > 0) | split(" ") | { key: "\(.[0]) \(.[1]) \(.[2])", value: .[3] }) | from_entries) as $sum
  | ($m.packages | map({ key: .id, value: . }) | from_entries) as $pkg
  | ($m.resolve.nodes | map({ key: .id, value: [ .deps[] | select(any(.dep_kinds[]; .kind == null)) | .pkg ] }) | from_entries) as $deps
  | [ $m.packages[] | select(.name == "daemon" or .name == "utils") | select(.source == null) | .id ] as $roots
  | ({ seen: {}, todo: $roots }
     | until(.todo | length == 0;
         .todo[0] as $id | .todo |= .[1:]
         | if .seen[$id] then . else .seen[$id] = true | .todo += ($deps[$id] // []) end)
     | .seen) as $seen
  | bom + {
      components: [ $m.packages[] | select($seen[.id]) | . as $p
        | { type: (if ($roots | index($p.id)) then "application" else "library" end),
            "bom-ref": $p.id, name: $p.name, version: $p.version }
          + (if $p.source != null then { purl: "pkg:cargo/\($p.name)@\($p.version)" } else {} end)
          + (if $p.license != null then { licenses: [ { expression: ($p.license | spdx) } ] } else {} end)
          + ($sum["\($p.name) \($p.version) \($p.source)"] as $h | if $h != null then { hashes: [ { alg: "SHA-256", content: $h } ] } else {} end)
      ],
      dependencies: [ $m.packages[] | select($seen[.id]) | { ref: .id, dependsOn: [ $deps[.id][]? | select($seen[.]) ] } ]
    };

def deb_bom:
  . as $b
  | ($ARGS.named.debs | split("\n") | map(select(length > 0) | split("\t"))) as $d
  | $b
  | .components += [ $d[] | { type: "library", "bom-ref": "deb:\(.[0]):\(.[2])", name: .[0], version: .[1],
                              purl: "pkg:deb/debian/\(.[0])@\(.[1])?arch=\(.[2])" } ]
  | .dependencies += [ $d[] | { ref: "deb:\(.[0]):\(.[2])", dependsOn: [] } ];

if has("packages") then rust_bom elif .bomFormat == "CycloneDX" then deb_bom else error("sbom.jq: input is neither cargo metadata nor a BOM") end
