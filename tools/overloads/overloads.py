#!/usr/bin/env python3 -I
# Usage: python3 -I tools/overloads/overloads.py [--root REPO] [--out OVERLOADS.tsv] [--verbose]
# Generates OVERLOADS.tsv (module<TAB>scope<TAB>name<TAB>ordinal<TAB>signature) by RULEBOOK 2.2:
# for each module (LEDGER.csv rs_path stem; kinds header/source; header first, then source),
# an overload set = same name in same scope (namespace/class chain); ordered by first
# declaration; a definition with the signature of a declared member is not new; constructors
# are `new`; operators are named per R4.21; copy/move ctors, copy/move assignment, `= delete`,
# destructors, ostream `operator<<` (glue only) and inactive #if branches are skipped.
# Only sets with >= 2 members are emitted. Heuristic C++ parsing (no preprocessing of macros).
# Known heuristics: anonymous-namespace functions share the enclosing scope; platform macros
# are evaluated with the RULEBOOK R4.27 table; NDEBUG-style macros keep both branches.
import argparse, csv, os, re, sys, warnings
warnings.simplefilter("ignore")

DEFINED = {
    "__linux__", "__GNUC__", "WITH_OPENSSL", "WITH_UTP", "__cplusplus",
    "HAVE_FLOCK", "HAVE_POSIX_FADVISE", "HAVE_PREAD", "HAVE_PWRITE", "HAVE_FALLOCATE64",
    "HAVE_POSIX_FALLOCATE", "HAVE_MKDTEMP", "HAVE_GETMNTENT", "HAVE_SYS_STATVFS_H",
    "HAVE_COPY_FILE_RANGE", "USE_COPY_FILE_RANGE", "USE_SENDFILE64", "F_OFD_SETLK",
    "WIDE_INTEGER_HAS_LIMB_TYPE_UINT64",
}
VALUES = {"__cplusplus": 202002, "OPENSSL_VERSION_NUMBER": 0x30000000, "__GNUC__": 14}
BOTH = {"NDEBUG", "TR_ENABLE_ASSERTS", "TR_FORCE_ASSERTIONS"}

OPNAMES = {
    "==": "eq", "!=": "ne", "<": "lt", ">": "gt", "<=": "le", ">=": "ge", "()": "call",
    "[]": "index", "=": "assign", "+": "add", "-": "sub", "*": "mul", "/": "div", "%": "rem",
    "+=": "add_assign", "-=": "sub_assign", "*=": "mul_assign", "/=": "div_assign",
    "%=": "rem_assign", "|": "bitor", "&": "bitand", "^": "bitxor", "~": "bitnot",
    "|=": "bitor_assign", "&=": "bitand_assign", "^=": "bitxor_assign", "<<": "shl",
    ">>": "shr", "->": "arrow", "++": "inc", "--": "dec", "!": "not", "&&": "and", "||": "or",
    "<<=": "shl_assign", ">>=": "shr_assign", "<=>": "cmp",
}


def eval_cond(expr):
    if any(b in expr for b in BOTH):
        return None  # both branches
    e = re.sub(r"defined\s*\(\s*(\w+)\s*\)|defined\s+(\w+)",
               lambda m: "1" if (m.group(1) or m.group(2)) in DEFINED else "0", expr)
    e = re.sub(r"\b0[xX][0-9a-fA-F]+[uUlL]*", lambda m: str(int(m.group(0).rstrip("uUlL"), 16)), e)
    e = re.sub(r"\b\d+[uUlL]+\b", lambda m: m.group(0).rstrip("uUlL"), e)
    e = re.sub(r"[A-Za-z_]\w*", lambda m: str(VALUES.get(m.group(0), 0)), e)
    e = e.replace("&&", " and ").replace("||", " or ")
    e = re.sub(r"!(?!=)", " not ", e)
    try:
        return bool(eval(e, {"__builtins__": {}}, {}))
    except Exception:
        return False


def preprocess(src):
    """Strip comments, strings, inactive #if branches and directives; keep it one token stream."""
    out = []; i = 0; n = len(src)
    while i < n:
        if src.startswith("//", i):
            j = src.find("\n", i); i = n if j < 0 else j
        elif src.startswith("/*", i):
            j = src.find("*/", i + 2); i = n if j < 0 else j + 2; out.append(" ")
        elif src[i] == '"':
            if i and src[i - 1] == "R":  # raw string
                m = re.match(r'"([^(]*)\(', src[i:])
                end = ")" + m.group(1) + '"'
                j = src.find(end, i); i = n if j < 0 else j + len(end)
            else:
                j = i + 1
                while j < n and src[j] != '"':
                    j += 2 if src[j] == "\\" else 1
                i = j + 1
            out.append(' "" ')
        elif src[i] == "'":
            m = re.match(r"'(\\.[^']*|[^\\'])'", src[i:i + 12])
            if m: out.append(" 0 "); i += m.end()
            else: out.append("'"); i += 1  # digit separator
        else:
            out.append(src[i]); i += 1
    text = "".join(out)
    text = re.sub(r"\\\n", " ", text)
    res = []; stack = []  # (active_parent, taken, active_now)
    active = True
    for line in text.split("\n"):
        m = re.match(r"\s*#\s*(\w+)\s*(.*)", line)
        if m:
            d, rest = m.group(1), m.group(2).strip()
            if d in ("if", "ifdef", "ifndef"):
                if d == "if": c = eval_cond(rest)
                else:
                    c = (rest.split()[0] in DEFINED) if d == "ifdef" else (rest.split()[0] not in DEFINED)
                    if rest.split()[0] in BOTH: c = None
                parent = active
                stack.append([parent, c is None or c, c is None])
                active = parent and (c is None or c)
            elif d == "elif" and stack:
                parent, taken, both = stack[-1]
                c = eval_cond(rest)
                if both: active = parent
                elif taken: active = False
                else:
                    active = parent and (c is None or c)
                    stack[-1][1] = taken or active
            elif d == "else" and stack:
                parent, taken, both = stack[-1]
                active = parent if both else (parent and not taken)
            elif d == "endif" and stack:
                parent, _, _ = stack.pop(); active = parent
            res.append("")
            continue
        res.append(line if active else "")
    text = "\n".join(res)
    text = re.sub(r"\[\[[^\]]*\]\]", " ", text)
    text = re.sub(r"__attribute__\s*\(\(.*?\)\)", " ", text)
    return text


TOK = re.compile(r"[A-Za-z_]\w*|\d[\w.']*|::|->|<<=|>>=|<=>|<<|<=|>=|==|!=|\+\+|--|&&|\|\||[+\-*/%&|^]=|\S")
WORDRE = re.compile(r"[A-Za-z_]\w*")
BUILTIN = {"int", "char", "long", "short", "unsigned", "signed", "double", "float", "bool",
           "void", "const", "auto", "size_t"}
NOTFN = {"if", "while", "for", "switch", "decltype", "noexcept", "alignas", "sizeof", "static_assert",
         "return", "catch", "typeof", "requires", "__attribute__"}


def norm_type(toks):
    toks = [t for t in toks if t not in ("typename", "struct", "class", "enum", "volatile")]
    if toks and toks[0] == "std" and len(toks) > 1 and toks[1] == "::":
        toks = toks[2:]
    while len(toks) > 1 and toks[-1] == "const":  # top-level const is not part of the signature
        toks = toks[:-1]
    # move leading const after the base type name (before first * or &)
    if toks and toks[0] == "const":
        toks = toks[1:]
        k = 0
        depth = 0
        while k < len(toks):
            if toks[k] == "<": depth += 1
            elif toks[k] == ">": depth -= 1
            elif depth == 0 and toks[k] in ("*", "&", "&&"): break
            k += 1
        toks = toks[:k] + ["const"] + toks[k:]
    s = ""
    for t in toks:
        if s and WORDRE.match(t[0]) and (WORDRE.match(s[-1]) or s[-1].isdigit() or s[-1] in ">*&"):
            s += " "
        s += t
    return s


def strip_tpl(toks):
    """Drop leading template<...> prefixes (their '=' defaults are not initializers)."""
    while len(toks) > 1 and toks[0] == "template" and toks[1] == "<":
        d = 0
        for k in range(1, len(toks)):
            if toks[k] == "<": d += 1
            elif toks[k] == ">":
                d -= 1
                if d == 0:
                    toks = toks[k + 1:]; break
        else:
            return []
    return toks


def drop_nested_names(p):
    """Drop parameter names inside nested parens (std::function<bool(T name)>)."""
    out = []; d = 0
    for k, t in enumerate(p):
        if t == "(": d += 1
        elif t == ")": d -= 1
        if (d > 0 and WORDRE.fullmatch(t) and t not in BUILTIN and t not in ("const", "typename")
                and 0 < k < len(p) - 1 and p[k + 1] in (")", ",")
                and (WORDRE.fullmatch(p[k - 1]) or p[k - 1] in (">", "*", "&", "&&"))):
            continue
        out.append(t)
    return out


def split_params(toks):
    parts = []; cur = []; depth = 0; ang = 0
    for t in toks:
        if t in "([{": depth += 1
        elif t in ")]}": depth -= 1
        elif t == "<" and depth == 0: ang += 1
        elif t == ">" and depth == 0 and ang: ang -= 1
        if t == "," and depth == 0 and ang == 0:
            parts.append(cur); cur = []
        else:
            cur.append(t)
    if cur: parts.append(cur)
    return parts


def param_type(p):
    # drop default argument
    d = 0
    for k, t in enumerate(p):
        if t in "([{": d += 1
        elif t in ")]}": d -= 1
        elif t == "=" and d == 0: p = p[:k]; break
    if p == ["..."] or p == [".", ".", "."]: return "..."
    # drop trailing parameter name
    if len(p) >= 2 and WORDRE.fullmatch(p[-1]) and p[-1] not in BUILTIN and p[-1] != "const" \
            and p[-2] not in ("::", "<", ","):
        p = p[:-1]
    # array suffix  name[]  -> keep as is
    return norm_type(drop_nested_names(p))


class Decl:
    pass


def parse_file(path, ctx):
    src = open(path, encoding="utf-8", errors="replace").read()
    toks = TOK.findall(preprocess(src))
    decls = []
    scopes = []  # (kind, name) kind in ns/class/transparent
    i = 0; n = len(toks)

    def cur_scope():
        return [x for k, nm in scopes if k in ("ns", "class") for x in nm]

    def skip_braces(i):  # toks[i] == "{"
        d = 0
        while i < n:
            if toks[i] == "{": d += 1
            elif toks[i] == "}":
                d -= 1
                if d == 0: return i + 1
            i += 1
        return i

    stmt = []
    while i < n:
        t = toks[i]
        if t == "}":
            if scopes: scopes.pop()
            stmt = []; i += 1
            if i < n and toks[i] == ";": i += 1
            continue
        if t == ";":
            handle(stmt, False, decls, cur_scope()); stmt = []; i += 1; continue
        if t in ("public", "private", "protected") and not stmt and i + 1 < n and toks[i + 1] == ":":
            i += 2; continue
        if t == "{":
            kinds = strip_tpl([x for x in stmt])
            first_paren = next((k for k, x in enumerate(kinds) if x == "("), None)
            if "namespace" in kinds and first_paren is None and "using" not in kinds:
                nm = kinds[kinds.index("namespace") + 1:]
                parts = [x for x in nm if x != "::"]
                if parts and parts[0] == "{": parts = []
                # nested a::b -> push each
                scopes.append(("ns", parts))
                stmt = []; i += 1; continue
            if kinds[:1] == ["extern"] and first_paren is None:
                scopes.append(("transparent", [])); stmt = []; i += 1; continue
            cls = None
            if first_paren is None and "enum" not in kinds and "=" not in kinds:
                for kw in ("class", "struct", "union"):
                    if kw in kinds:
                        k = kinds.index(kw) + 1
                        if k < len(kinds) and WORDRE.fullmatch(kinds[k]) and kinds[k] not in ("final",):
                            cls = kinds[k]
                        break
            if cls is not None:
                scopes.append(("class", [cls])); stmt = []; i += 1; continue
            # not a scope: enum / variable init / function body / init-list brace
            pre = kinds[:first_paren if first_paren is not None else len(kinds)]
            is_var = any(x == "=" and (k == 0 or pre[k - 1] != "operator") for k, x in enumerate(pre)) or first_paren is None
            has_initlist = False
            if first_paren is not None:
                d = 0
                for k, x in enumerate(kinds):
                    if x == "(": d += 1
                    elif x == ")": d -= 1
                    elif x == ":" and d == 0 and k > first_paren: has_initlist = True
            prev = stmt[-1] if stmt else ""
            if is_var or (has_initlist and (WORDRE.fullmatch(prev) or prev == ">")):
                stmt.append("{"); stmt.append("}")  # placeholder, keep statement going
                i = skip_braces(i); continue
            handle(stmt, True, decls, cur_scope())
            stmt = []; i = skip_braces(i)
            if i < n and toks[i] == ";": i += 1
            continue
        stmt.append(t); i += 1
    return decls


def handle(stmt, body, decls, scope):
    toks = list(stmt)
    if not toks: return
    # explicit instantiations (`template X f(...)`) and explicit specialisations (`template<> f(...)`)
    # are not new members
    if toks[0] == "template" and (len(toks) < 2 or toks[1] != "<" or toks[2:3] == [">"]): return
    # strip template<...> prefix(es); keep their parameter kinds (typename / size_t ...)
    # so that template overloads selected by explicit template argument stay distinct
    tpl = []
    while toks and toks[0] == "template" and len(toks) > 1 and toks[1] == "<":
        d = 0
        for k in range(1, len(toks)):
            if toks[k] == "<": d += 1
            elif toks[k] == ">":
                d -= 1
                if d == 0:
                    for part in split_params(toks[2:k]):
                        if "=" in part: part = part[:part.index("=")]
                        tpl.append(" ".join(part[:-1]) if len(part) > 1 else " ".join(part))
                    toks = toks[k + 1:]; break
        else:
            return
    if not toks or toks[0] in ("using", "typedef", "friend", "namespace", "static_assert", "enum"):
        return
    # find function name '('
    depth = 0; idx = None
    for k, t in enumerate(toks):
        if t == "=" and depth == 0: return  # variable with initializer (operator= handled below)
        if t == "operator":
            idx = k; break
        if t == "(" and depth == 0:
            prev = toks[k - 1] if k else ""
            if k and WORDRE.fullmatch(prev) and prev not in NOTFN:
                idx = k; break
            if prev == ">" or prev == "~": pass
            if k and toks[k + 1:k + 2] in (["*"], ["&"], ["&&"]): return
            depth += 1 if False else 0
    if idx is None: return
    if toks[idx] == "operator":
        k = idx + 1
        if toks[k:k + 2] == ["(", ")"]: opname = "()"; k += 2
        else:
            op = []
            while k < len(toks) and toks[k] != "(":
                op.append(toks[k]); k += 1
            if op and op[0] == "[" : opname = "[]"
            elif op and all(not WORDRE.match(x) for x in op): opname = "".join(op)
            else: opname = " ".join(op)
        name = "operator " + opname; pstart = k; nameidx = idx
    else:
        name = toks[idx - 1]; pstart = idx; nameidx = idx - 1
        if nameidx and toks[nameidx - 1] == "~": return
    if pstart >= len(toks) or toks[pstart] != "(": return
    # qualifier
    qual = []; k = nameidx
    while k >= 2 and toks[k - 1] == "::":
        k -= 2
        if toks[k] == ">":  # template args in qualifier
            d = 0
            while k >= 0:
                if toks[k] == ">": d += 1
                elif toks[k] == "<":
                    d -= 1
                    if d == 0: break
                k -= 1
            k -= 1
        qual.insert(0, toks[k])
    before = toks[:k] if qual or True else []
    before = toks[:k if qual else nameidx]
    # matching paren
    d = 0; pend = None
    for j in range(pstart, len(toks)):
        if toks[j] == "(": d += 1
        elif toks[j] == ")":
            d -= 1
            if d == 0: pend = j; break
    if pend is None: return
    params = split_params(toks[pstart + 1:pend])
    ptypes = [param_type(p) for p in params]
    ptypes = [p for p in ptypes if p not in ("void",)] if len(ptypes) == 1 else ptypes
    tail = toks[pend + 1:]
    if "delete" in tail and "=" in tail: return
    full_scope = scope + qual
    cls = full_scope[-1] if full_scope else ""
    is_ctor = False
    if name.startswith("operator "):
        opn = name[9:]
        if opn.startswith("<<") and ptypes and "ostream" in ptypes[0]: return
        if opn in OPNAMES:
            rname = "operator_" + OPNAMES[opn]
        else:
            rname = "operator_" + re.sub(r"\s+", "_", re.sub(r"[^\w\s]", "_", opn)).strip("_")
            rname = re.sub(r"_+", "_", rname)
        if opn == "*" and len(ptypes) == (0 if cls else 1): rname = "operator_deref"
        name_out = rname
        if opn == "=" and ptypes and re.fullmatch(r"%s(const)?(&|&&)" % re.escape(cls), ptypes[0].replace(" ", "")):
            return
    else:
        if not before and not (cls and name == cls): return  # no return type: macro or unknown
        if cls and name == cls and (not before or all(b in ("explicit", "constexpr", "inline", "TR_CONSTEXPR20", "TR_CONSTEXPR14") or b.startswith("TR_CONSTEXPR") or b == "virtual" for b in before)) :
            is_ctor = True
            if ptypes and re.fullmatch(r"%s(const)?(&|&&)" % re.escape(cls), ptypes[0].replace(" ", "")):
                rest_default = all("=" in p for p in params[1:])
                if rest_default: return  # copy/move ctor
            name_out = "new"
        else:
            name_out = name
    dd = Decl()
    dd.scope = scope; 
    dd.name = name_out; dd.isctor = is_ctor
    dd.const = "const" in tail[:3] or (tail[:1] == ["const"])
    dd.params = ptypes
    dd.sig = "%s(%s)%s" % (name_out if name_out != "new" else cls + "::" + name, ", ".join(ptypes), " const" if dd.const else "")
    dd.body = body
    dd.tpl = tuple(tpl)
    dd.key = (tuple(full_scope), name_out, tuple(re.sub(r"\s", "", p) for p in ptypes), dd.const, dd.tpl)
    dd.fullscope = full_scope; dd.qualified = bool(qual)
    dd.sig = ("%s(%s)%s" % (name_out, ", ".join(ptypes), " const" if dd.const else ""))
    decls.append(dd)


def build_module(files, root):
    ctx = {"nsextra": []}
    members = []  # (fullscope, name, sig, key)
    seen = {}
    for f in files:
        ds = parse_file(f, ctx)
        for d in ds:
            fs = d.fullscope
            if d.key in seen: continue
            if d.qualified:
                # definition: try suffix-match against declared members
                hit = None
                for m in members:
                    if m["name"] == d.name and tuple(m["params"]) == tuple(re.sub(r"\s", "", p) for p in d.params) \
                            and m["const"] == d.const and tuple(m["scope"][-len(fs):]) == tuple(fs):
                        hit = m; break
                if hit: continue
            m = {"scope": tuple(fs), "name": d.name, "sig": d.sig, "params": tuple(re.sub(r"\s", "", p) for p in d.params),
                 "const": d.const, "file": os.path.basename(f), "tpl": d.tpl}
            seen[d.key] = m
            members.append(m)
    return members


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--root", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    ap.add_argument("--out", default=None)
    ap.add_argument("--verbose", action="store_true")
    a = ap.parse_args()
    root = os.path.abspath(a.root)
    out = a.out or os.path.join(root, "OVERLOADS.tsv")
    mods = {}
    order = []
    with open(os.path.join(root, "LEDGER.csv"), newline="") as fh:
        for r in csv.DictReader(fh):
            if r["kind"] not in ("header", "source"): continue
            m = os.path.splitext(os.path.basename(r["rs_path"]))[0]
            if m not in mods: mods[m] = []; order.append(m)
            mods[m].append((0 if r["kind"] == "header" else 1, r["upstream_path"]))
    rows = []
    for m in order:
        files = [os.path.join(root, "upstream", p) for _, p in sorted(mods[m], key=lambda x: x[0])]
        files = [f for f in files if os.path.exists(f)]
        members = build_module(files, root)
        sets = {}
        for mem in members:
            sets.setdefault((mem["scope"], mem["name"]), []).append(mem)
        for (scope, name), ms in sets.items():
            if len(ms) < 2: continue
            # members whose signature text collides with another member's are told apart by
            # their template parameter kinds: `template<size_t> get_if()` vs `template<typename> get_if()`
            sigs = [mem["sig"] for mem in ms]
            for k, mem in enumerate(ms, 1):
                sig = mem["sig"]
                if sigs.count(sig) > 1 and mem["tpl"]:
                    sig = "template<%s> %s" % (", ".join(mem["tpl"]), sig)
                rows.append((m, "::".join(scope), name, str(k), sig))
    with open(out, "w") as fh:
        for r in rows: fh.write("\t".join(r) + "\n")
    print("wrote %s (%d rows)" % (out, len(rows)), file=sys.stderr)


if __name__ == "__main__":
    main()
