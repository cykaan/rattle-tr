# Rattle'da gövdesindeki çağrılar `const fn` olmayan `const fn`'lerin, Rattle derlemesi için `const`'suz ikizini
# yazar (asıl `#[cfg(not(feature = "rattle"))]` ile kalır). Verilen adlarla başlar; sonra Rust derleyicisinin
# "non-const ... in constant functions" hatalarından zinciri izler.
import json, re, subprocess, sys
path, names = sys.argv[1], sys.argv[2].split(',')
def ikiz(s, n):
    m = re.search(r'\n((?:    #\[[^\n]*\]\n|    ///[^\n]*\n)*)    pub const fn ' + n + r'\b', s)
    if not m or '#[cfg(not(feature = "rattle"))]' in m.group(1): return s, False
    start = m.start() + 1
    j = s.index('{', m.end()); d = 0; k = j
    while True:
        if s[k] == '{': d += 1
        elif s[k] == '}':
            d -= 1
            if d == 0: break
        k += 1
    fn = s[start:k + 1]
    rattle = ('\n\n    // rattle-tr: Rattle\'da bu gövdenin çağırdıkları `const fn` değil; aynı fonksiyon `const` olmadan.\n'
              '    #[cfg(feature = "rattle")]\n' + fn.replace('    pub const fn', '    pub fn', 1))
    return s[:start] + '    #[cfg(not(feature = "rattle"))]\n' + fn + rattle + s[k + 1:], True
s = open(path).read()
for n in names: s, _ = ikiz(s, n)
open(path, 'w').write(s)
for tur in range(20):
    r = subprocess.run(['cargo', 'build', '--message-format=json', '--features', 'rattle'], capture_output=True, text=True)
    yeni = []
    for line in r.stdout.splitlines():
        try: m = json.loads(line)
        except: continue
        if m.get('reason') != 'compiler-message' or m['message']['level'] != 'error': continue
        d = m['message']
        if 'in constant functions' not in d['message']: continue
        ln = [sp for sp in d['spans'] if sp['is_primary']][0]['line_start']
        L = open(path).read().split('\n')
        i = ln - 1
        while i >= 0 and 'pub const fn ' not in L[i]: i -= 1
        if i >= 0: yeni.append(re.search(r'pub const fn (\w+)', L[i]).group(1))
    if not yeni: print('tamam, tur', tur); break
    s = open(path).read()
    for n in set(yeni): s, _ = ikiz(s, n)
    open(path, 'w').write(s)
    print('tur', tur, sorted(set(yeni)))
