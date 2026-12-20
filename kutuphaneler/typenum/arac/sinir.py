# Rattle derlemesinde `Unsigned` yalnız somut sayılarda var; genel impl'lere eksik sınırı (`where X: Unsigned`)
# derleyicinin hatalarından ekler. Her ekleme `#[cfg_attr(feature = "rattle", ...)]` değil, doğrudan sınırdır:
# asıl derlemede de genel impl bu sınırı zaten sağladığından davranış değişmez.
import json, re, subprocess, sys, os
os.chdir(sys.argv[1]); feats = sys.argv[2]
def norm(t):
    t = re.sub(r'\b(bit|uint|int|marker_traits|type_operators|private|array)::', '', t)
    return t
for tur in range(60):
    r = subprocess.run(['cargo', 'build', '--message-format=json', '--features', feats], capture_output=True, text=True)
    errs = []
    for line in r.stdout.splitlines():
        try: m = json.loads(line)
        except: continue
        if m.get('reason') != 'compiler-message': continue
        d = m['message']
        if d['level'] != 'error': continue
        mm = re.match(r'the trait bound `(.+): (?:[a-z_]+::)*(Unsigned|Integer)` is not satisfied', d['message'])
        sp = [s for s in d['spans'] if s['is_primary']]
        if not mm:
            m2 = re.match(r'no associated function or constant named `\w+` found for struct `(?:[a-z_]+::)*((NInt|UInt)<.+>)` in the current scope', d['message'])
            if m2:
                mm = type('M', (), {'group': lambda self, k, a=m2: {1: a.group(1), 2: 'Integer' if a.group(2) == 'NInt' else 'Unsigned'}[k]})()
        if not mm or not sp: errs.append(('?', d['message'], sp[0]['file_name'] + ':' + str(sp[0]['line_start']) if sp else '')); continue
        errs.append((norm(mm.group(1)), mm.group(2), sp[0]['file_name'], sp[0]['line_start']))
    if not errs: print('hata yok, tur', tur); break
    other = [e for e in errs if e[0] == '?']
    fix = {}
    for e in errs:
        if e[0] == '?': continue
        fix.setdefault((e[2], e[3]), set()).add(f'{e[0]}: {e[1]}')
    if not fix:
        print('başka hatalar:', other[:5]); break
    changed = 0
    by_file = {}
    for (f, ln), bs in fix.items(): by_file.setdefault(f, []).append((ln, bs))
    for f, items in by_file.items():
        lines = open(f).read().split('\n')
        done = set()
        for ln, bs in sorted(items, reverse=True):
            i = ln - 1
            while i >= 0 and not re.match(r'\s*(unsafe\s+)?impl\b', lines[i]): i -= 1
            if i < 0 or i in done and False: continue
            # başlığın sonu: başlıktaki ilk derinlik-0 `{`
            j = i; text = '\n'.join(lines[i:i + 40])
            depth = 0; pos = None
            for k, c in enumerate(text):
                if c == '<': depth += 1
                elif c == '>' and text[k-1] != '-': depth -= 1
                elif c == '{' and depth == 0: pos = k; break
            if pos is None: continue
            head = text[:pos]
            new = [b for b in sorted(bs) if b.replace(' ', '') not in head.replace(' ', '')]
            if not new: continue
            if re.search(r'\bwhere\b', head):
                head = re.sub(r'\bwhere\b', 'where\n    ' + ',\n    '.join(new) + ',', head, count=1)
            else:
                head = head.rstrip() + '\nwhere\n    ' + ',\n    '.join(new) + ',\n'
            text = head + text[pos:]
            lines[i:i + 40] = text.split('\n')[:len(text.split('\n'))]
            changed += 1
        open(f, 'w').write('\n'.join(lines))
    print('tur', tur, 'hata', len(errs), 'düzeltilen impl', changed, 'diğer', len(other))
    if changed == 0: print(other[:5]); break
