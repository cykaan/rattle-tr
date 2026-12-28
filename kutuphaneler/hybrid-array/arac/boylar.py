# Rattle'da tanımlanan boylar (`python3 arac/boylar.py`): asıl liste `#[cfg(not(feature = "rattle"))]` ile kalır, altına
# yalnız aşağıdaki boyların `rattle` ikizi yazılır. Sebep: 553 boyun kanıtı antt'in terim sınırını (2^29) aşıyor.
# Başka bir boy gerekince BOYLAR'a eklenip yeniden çalıştırılır ve kanıt yinelenir.
import os, re
BOYLAR = {*range(129), 136, 144, 160, 168, 192, 200, 208, 224, 256, 384, 448, 512, 768, 896, 1024, 2048, 4096, 8192}
yol = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'src', 'sizes.rs')
BAS, NOT, AC = 'impl_array_sizes_with_import! {', '#[cfg(not(feature = "rattle"))]\n', '\n\n// rattle-tr: Rattle\'da tanımlı boylar (`arac/boylar.py`).\n#[cfg(feature = "rattle")]\n'
s = open(yol).read()
i = s.index('\n' + BAS) + 1 if NOT + BAS not in s else s.index(NOT + BAS)
son = s.index('\n}', i) + 2
asil = s[i:son].removeprefix(NOT)
if s[son:].startswith(AC): son = s.index('\n}', son + len(AC)) + 2
satir = re.findall(r'(?m)^    (\d+) => U\1,$', asil)
eksik = BOYLAR - {int(x) for x in satir}
assert not eksik, eksik
ikiz = BAS + '\n    base,\n' + ''.join(f'    {n} => U{n},\n' for n in sorted(BOYLAR)) + '}'
open(yol, 'w').write(s[:i] + NOT + asil + AC + ikiz + s[son:])
print(len(satir), '->', len(BOYLAR))
