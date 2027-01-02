"""Compares the launcher's settings with what each engine's source accepts. Usage: python parity.py [--write]
--write puts the facts into engine-settings.json, which the launcher uses. Exit 1: a setting neither engine reads."""
import re, json, sys, os
here = os.path.dirname(os.path.abspath(__file__)); root = os.path.dirname(here)
def table(*files):
    out, consts = {}, {}
    texts = [open(os.path.join(root, f), encoding='utf-8').read() for f in files]
    word = re.compile(r'\b(?:c|choice|ch|v|t)\(\s*"([^"]*)"|text:\s*"([^"]*)"')
    texts = [re.sub(r'(?:&)?numbers!\s*[\[(](.*?)[\])]', lambda m: '&[' + ', '.join('c("%s", 0)' % n.strip() for n in m[1].split(',') if n.strip()) + ']', s, flags=re.S) for s in texts]
    for s in texts:
        for m in re.finditer(r'(?:pub(?:\([a-z]+\))?\s+)?(?:const|static)\s+([A-Z_0-9]+)\s*:\s*&(?:\'static )?\[\s*Choice\s*\]\s*=\s*&\[(.*?)\];', s, re.S):
            consts[m[1]] = [a or b for a, b in word.findall(m[2])]
    for s in texts:
        for part in re.split(r'\bSetting \{', s)[1:]:
            k = re.search(r'\bkey:\s*"([^"]+)"', part[:400]); c = re.search(r'choices:\s*(?:&\[(.*?)\]\s*,\s*\n\s*when|([A-Z_0-9]+)\s*,)', part, re.S)
            if not k or not c: continue
            out[k[1]] = [a or b for a, b in word.findall(c[1])] if c[1] is not None else consts.get(c[2], ['?' + c[2]])
    return out
def plain(file, out):
    """untested("key", "label", "about", offset, Kind, CHOICES, When)"""
    s = open(os.path.join(root, file), encoding='utf-8').read(); consts = {m[1]: [a or b for a, b in word.findall(m[2])] for m in re.finditer(r'const\s+([A-Z_0-9]+)\s*:\s*&(?:\'static )?\[Choice\]\s*=\s*&\[(.*?)\];', s, re.S)}
    for m in re.finditer(r'\b(?:untested|[a-z_]+)\(\s*"([a-z0-9_]+)",\s*"(?:[^"\\]|\\.)*",\s*"(?:[^"\\]|\\.)*",\s*0x[0-9a-f]+,\s*Kind::\w+,\s*(?:&\[(.*?)\]|([A-Z_0-9]+)),\s*When', s, re.S):
        out.setdefault(m[1], [a or b for a, b in word.findall(m[2])] if m[2] is not None else consts.get(m[3], ['?' + str(m[3])]))
    return out
def starts(file):
    """Native's options that count from the next start. They live in menu_style.ini, with other words than settings.ini."""
    s = open(os.path.join(root, file), encoding='utf-8').read(); pair = re.compile(r'\(\s*("[^"]*"|[a-z_:A-Z]+),\s*"([^"]*)"\s*\)')
    consts = {m[1]: [a.strip('"') for a, b in pair.findall(m[2])] for m in re.finditer(r'const\s+([A-Z_0-9]+)\s*:\s*&\[\(&str, &str\)\]\s*=\s*&\[(.*?)\];', s, re.S)}; out = {}
    for part in re.split(r'\bStart \{', s)[2:]:
        k = re.search(r'key:\s*"([^"]+)"', part[:200]); v = re.search(r'values:\s*(?:&\[(.*?)\]\s*,\s*\n?\s*first|([A-Z_0-9]+))', part, re.S); f = re.search(r'first:\s*Some\("([^"]+)"\)', part)
        if k and 'Store::Menu' in part[:300]: out[k[1]] = {'values': [a.strip('"') for a, b in pair.findall(v[1])] if v and v[1] is not None else consts.get(v[2], ['?']) if v else ['?'], 'env': f[1] if f else None}
    return out
word = re.compile(r'\b(?:c|choice|ch|v|t)\(\s*"([^"]*)"|text:\s*"([^"]*)"')
C, N = 'crates/larp-game/src/settings.rs', 'native/crates/larp-game/src/settings.rs'
classic = plain(C, table(C)); native = plain(N, table(N)); menu = starts('native/crates/potato-pc/src/panels/f1/extra.rs')
ALIAS = dict(re.findall(r'"(\w+)" => "(\w+)",', re.search(r'fn potato_key.*?other => other', open(os.path.join(root, 'native/crates/potato-pc/src/settings/mod.rs'), encoding='utf-8').read(), re.S)[0]))
for a, b in ALIAS.items():
    if b in native: native.setdefault(a, native[b])
cat = json.load(open(os.path.join(here, 'catalog.json'), encoding='utf-8-sig'))['settings']
ids = {s['a']['k']: s for s in cat}
import subprocess
named = set(re.findall(r'"(LARP_[A-Z0-9_]+)"', subprocess.run(['git', 'grep', '-hoE', '"LARP_[A-Z0-9_]+"', '--', 'native/crates/*.rs', 'crates/larp-hle/src/aimassist.rs', 'crates/larp-hle/src/screenfx.rs'], cwd=root, capture_output=True, text=True).stdout))
[t.update(color_temperature=['-20%', '-10%', '0%', '+10%', '+20%']) for t in (classic, native)]; native.pop('display_mode', None)
DLSS = ['J', 'K', 'L', 'M']  # Native's models
facts = {}
for k, s in ids.items():
    e = {}
    if k in classic: e['classic'] = classic[k]
    if k in native: e['native'] = native[k]
    if s.get('store') == 'env': e = {'classic': s['a']['c']}; e.update({'native': s['a']['c']} if s['a']['e'] in named else {})
    if k == 'larp_dlss_preset': e['native'] = DLSS
    elif s.get('store') in ('menu', 'game'): e = {'classic': s['a']['c'], 'native': menu[k]['values'] if k in menu and '?' not in menu[k]['values'] else s['a']['c']}
    facts[k] = e
dead = [k for k, e in facts.items() if not e]
if __name__ == '__main__':
    print(len(classic), 'classic,', len(native), 'native,', len(ids), 'launcher')
    both = [k for k, e in facts.items() if len(e) == 2]; print('both', len(both))
    for n, t in (('classic', classic), ('native', native)):
        bad = {k: [c for c in ids[k]['a']['c'] if c.lower().rstrip('%') not in [x.lower().rstrip('%') for x in t[k]]] for k in ids if k in t}
        bad = {k: v for k, v in bad.items() if v}; print('\nREFUSED by', n, len(bad)); [print('  ', k, v[:6], '| takes', t[k][:8]) for k, v in bad.items()]
        print('NOT IN LAUNCHER', n, [k for k in t if k not in ids])
    print('\nONLY classic', [k for k, e in facts.items() if list(e) == ['classic']]); print('\nONLY native', [k for k, e in facts.items() if list(e) == ['native']])
    print('\nNEITHER', dead)
    if '--write' in sys.argv: json.dump(facts, open(os.path.join(here, 'engine-settings.json'), 'w', encoding='utf-8', newline='\n'), indent=0, ensure_ascii=False)
    sys.exit(1 if dead else 0)
