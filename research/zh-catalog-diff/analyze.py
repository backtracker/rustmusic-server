#!/usr/bin/env python3
"""Read-only catalog diff analysis for rustmusic-server zh i18n research."""
import json, re, os, collections

ROOT = "/tmp/opencode/research-zh-catalog-diff"
DESKTOP = "/home/nick/workspace/rustmusic-desktop/ui/translations"
I18N = os.path.join(ROOT, "frontend/src/lib/i18n")
OUT = os.path.join(ROOT, "research/zh-catalog-diff")

def flatten(tree, prefix="", out=None):
    if out is None: out = {}
    for k, v in tree.items():
        p = f"{prefix}.{k}" if prefix else k
        if isinstance(v, dict): flatten(v, p, out)
        elif isinstance(v, str): out[p] = v
    return out

def load_json(path):
    with open(path, encoding="utf-8") as f:
        return flatten(json.load(f))

den = load_json(os.path.join(DESKTOP, "en.json"))
dzh = load_json(os.path.join(DESKTOP, "zh.json"))
sen = load_json(os.path.join(I18N, "locales/en.json"))
sfr = load_json(os.path.join(I18N, "locales/fr.json"))

shared = sorted(set(den) & set(sen))
server_only = sorted(set(sen) - set(den))
desktop_only = sorted(set(den) - set(sen))
print("desktop en keys:", len(den), "desktop zh keys:", len(dzh), "server en keys:", len(sen), "server fr keys:", len(sfr))
print("shared:", len(shared), "desktop-only:", len(desktop_only), "server-only JSON:", len(server_only))
print("desktop en-zh key diff:", len(set(den) ^ set(dzh)))

# 1. divergent English text among shared keys
divergent = [(k, den[k], sen[k], dzh.get(k)) for k in shared if den[k] != sen[k]]
print("\n=== DIVERGENT (%d) ===" % len(divergent))
for k, de, se, dz in divergent:
    print(f"{k}\tDE={de!r}\tSE={se!r}\tZH={dz!r}")

# 2. placeholders and plural forms
ph = lambda s: sorted(re.findall(r"\{(\w+)\}", s))
ph_shared = [(k, den[k], sen[k], dzh.get(k)) for k in shared if ph(den[k]) != ph(sen[k])]
print("\n=== SHARED PLACEHOLDER MISMATCH en-vs-en (%d) ===" % len(ph_shared))
for row in ph_shared: print(row)
ph_zh = [(k, den[k], dzh.get(k)) for k in shared if ph(den[k]) != ph(dzh.get(k, ""))]
print("\n=== SHARED PLACEHOLDER MISMATCH desktop-en-vs-zh (%d) ===" % len(ph_zh))
for row in ph_zh: print(row)
forms = [k for k in shared if re.search(r"_(one|few|many|other|zero)$", k)]
print("\n=== SHARED PLURAL FORM KEYS (%d) ===" % len(forms))
for k in forms[:100]: print(k, "|", den[k], "|", sen[k], "|", dzh.get(k))
print("form suffix counts shared:", collections.Counter(re.search(r"_(one|few|many|other|zero)$", k).group(1) for k in forms))
print("form suffix counts server en:", collections.Counter(re.search(r"_(one|few|many|other|zero)$", k).group(1) for k in sen if re.search(r"_(one|few|many|other|zero)$", k)))
print("form suffix counts desktop en:", collections.Counter(re.search(r"_(one|few|many|other|zero)$", k).group(1) for k in den if re.search(r"_(one|few|many|other|zero)$", k)))

# 3. desktop-only top-level groups
groups = collections.Counter(k.split(".")[0] for k in desktop_only)
print("\n=== DESKTOP-ONLY GROUPS (%d groups, %d keys) ===" % (len(groups), len(desktop_only)))
for g, c in sorted(groups.items(), key=lambda x: (-x[1], x[0])): print(g, c)

# server-only groups
gso = collections.Counter(k.split(".")[0] for k in server_only)
print("\n=== SERVER-ONLY JSON GROUPS ===", dict(sorted(gso.items())))

# 4. TS catalogs
def parse_ts(path):
    text = open(path, encoding="utf-8").read()
    # split language blocks by lines like '    fr: {' or '    "fr": {'
    pat = re.compile(r'^\s{4}("?)(fr|en|es|de|it|ru)\1:\s*\{\s*$', re.M)
    matches = list(pat.finditer(text))
    blocks = {}
    kv = re.compile(r'^\s{12}("?)([A-Za-z0-9_.\-]+)\1:\s*"((?:[^"\\]|\\.)*)",?\s*$', re.M)
    for i, m in enumerate(matches):
        lang = m.group(2)
        start = m.end()
        end = matches[i+1].start() if i+1 < len(matches) else len(text)
        body = text[start:end]
        d = {}
        for km in kv.finditer(body):
            d[km.group(2)] = json.loads('"' + km.group(3) + '"')
        blocks[lang] = d
    return blocks

tsfiles = {"serverStrings.ts": "server", "ui.ts": "ui", "messages.ts": "msg", "errors.ts": "errors"}
ts = {}
for fn, ns in tsfiles.items():
    b = parse_ts(os.path.join(I18N, fn))
    ts[fn] = b
    print(f"\nTS {fn}: " + ", ".join(f"{l}={len(v)}" for l, v in b.items()))
    en_keys, fr_keys = set(b.get("en", {})), set(b.get("fr", {}))
    print("  en-fr key diff:", len(en_keys ^ fr_keys), "en_vs_fr_text_diff:", sum(1 for k in en_keys & fr_keys if b["en"][k] != b["fr"][k]))
    print("  placeholder mismatch en vs fr:", [(k, ph(b["en"][k]), ph(b["fr"][k])) for k in en_keys & fr_keys if ph(b["en"][k]) != ph(b["fr"][k])][:20])
    print("  plural-ish keys:", [k for k in en_keys if re.search(r"_(one|few|many|other|zero)$", k)][:20])

total_fr = sum(len(b.get("fr", {})) for b in ts.values())
total_en = sum(len(b.get("en", {})) for b in ts.values())
print("\nTS total fr keys:", total_fr, "en keys:", total_en)

# check overlap between TS catalogs and JSON
all_ts_keys = set()
for fn, ns in tsfiles.items():
    for k in ts[fn].get("fr", {}): all_ts_keys.add(f"{ns}.{k}")
print("TS keys overlapping server en.json:", len(all_ts_keys & set(sen)))
print("TS keys overlapping desktop en.json:", len(all_ts_keys & set(den)))
