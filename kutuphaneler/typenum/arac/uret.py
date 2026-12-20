# typenum'un Rattle sürümünü üretir: hesaplanan sabitler yerine hazır değerler (src/rattle_consts.rs).
import re, sys, os
os.chdir(sys.argv[1])
src = open('src/gen/consts.rs').read()
us = {int(m) for m in re.findall(r'pub type U(\d+) =\s*UInt<', src)}
ps = {int(m) for m in re.findall(r'pub type [PN](\d+) =\s*[PN]Int<', src)}
ns = sorted({int(m) for m in re.findall(r'pub type N(\d+) =\s*NInt<', src)})
need = set()
for n in us | ps:
    while n > 0:
        need.add(n); n >>= 1
def tr(n, bits, signed):
    v = n % (1 << bits)
    if signed and v >= 1 << (bits - 1): v -= 1 << bits
    return v
def ty(n):
    t = 'UTerm'
    for c in bin(n)[2:]: t = f'UInt<{t}, B{c}>'
    return t
FN = lambda names: ''.join(f"""
            {'#[cfg(feature = "i128")]' if '128' in n else ''}
            #[inline]
            fn to_{n.lower()}() -> {n.lower()} {{ ${n.lower()} }}""" for n in names)
CO = lambda names: ''.join(f"""
            {'#[cfg(feature = "i128")]' if '128' in n else ''}
            const {n}: {n.lower()} = ${n.lower()};""" for n in names)
UN = ['U8','U16','U32','U64','U128','USIZE','I8','I16','I32','I64','I128','ISIZE']
IN = ['I8','I16','I32','I64','I128','ISIZE']
out = ['''//! Rattle derlemesi (`rattle` özelliği): typenum'un sabitleri, hazır değer olarak.
//!
//! Asıl typenum `UInt<U, B>` ve `NInt<U>` için `U8`, `USIZE` gibi sabitleri tip parametrelerinden hesaplar
//! (`B::U8 | U::U8 << 1`). Rattle bir sabitin tip parametresine dayanmasına henüz izin vermiyor; bu dosya
//! `consts`'taki her sayı ve onların ön ekleri için değerleri hazır yazar (`arac/uret.py` üretti). Değerler
//! asıl hesapla aynıdır: her genişliğe kesilmiş bitler. `USIZE`/`ISIZE` 64 bit hedef içindir. Bu listede
//! olmayan bir sayı (ör. iki büyük sayının çarpımı) Rattle derlemesinde `Unsigned` değildir.
#![allow(missing_docs)]

#[allow(unused_imports)]
use crate::consts::*;
#[allow(unused_imports)]
use crate::{B0, B1, Integer, UInt, UTerm, Unsigned};

macro_rules! unsigned {
    ($t:ty, ''' + ', '.join(f'${n.lower()}:expr' for n in UN) + ''') => {
        impl Unsigned for $t {''' + CO(UN) + FN(UN) + '''
        }
    };
}

macro_rules! negative {
    ($t:ty, ''' + ', '.join(f'${n.lower()}:expr' for n in IN) + ''') => {
        impl Integer for $t {''' + CO(IN) + FN(IN) + '''
        }
    };
}
''']
def row(t, n):
    vals = [tr(n,8,0),tr(n,16,0),tr(n,32,0),tr(n,64,0),tr(n,128,0),tr(n,64,0),tr(n,8,1),tr(n,16,1),tr(n,32,1),tr(n,64,1),tr(n,128,1),tr(n,64,1)]
    return f"unsigned!({t}, {', '.join(map(str, vals))});"
for n in sorted(need):
    out.append(row(f'U{n}' if n in us else ty(n), n))
# Baştaki sıfırlı (kırpılmamış) biçimler: çıkarma gibi işlemler ara sonuçta bunları üretir
# (ör. hybrid-array'in `split`'i `Diff<N, U32>`). `GENIS` bite kadar hepsi.
GENIS = int(os.environ.get('GENIS', '11'))
out.append('// Baştaki sıfırlı biçimler (ara sonuçlar), %d bite kadar.' % GENIS)
for L in range(1, GENIS + 1):
    for n in range(0, 1 << (L - 1)):
        t = 'UTerm'
        for c in format(n, '0%db' % L): t = f'UInt<{t}, B{c}>'
        out.append(row(t, n))
for n in ns:
    vals = [tr(-n,8,1),tr(-n,16,1),tr(-n,32,1),tr(-n,64,1),tr(-n,128,1),tr(-n,64,1)]
    out.append(f"negative!(N{n}, {', '.join(map(str, vals))});")
open('src/rattle_consts.rs', 'w').write('\n'.join(out) + '\n')

def gate(path, header):
    s = open(path).read(); i = s.index(header)
    if 'rattle_consts.rs`\n' + header in s: return
    s = s[:i] + '#[cfg(not(feature = "rattle"))] // rattle-tr: Rattle derlemesinde `rattle_consts.rs`\n' + s[i:]
    open(path, 'w').write(s)
gate('src/uint.rs', 'impl<U: Unsigned, B: Bit> Unsigned for UInt<U, B> {')
gate('src/int.rs', 'impl<U: Unsigned + NonZero> Integer for NInt<U> {')
l = open('src/lib.rs').read()
if 'mod rattle_consts' not in l:
    l = l.replace('mod gen;\n', 'mod gen;\n#[cfg(feature = "rattle")]\nmod rattle_consts;\n', 1)
    open('src/lib.rs', 'w').write(l)
t = open('Cargo.toml').read()
if '\nrattle = []' not in t:
    t = t.replace('[features]\n', '[features]\n# rattle-tr: Rattle derlemesi; sabitler `src/rattle_consts.rs`ten gelir.\nrattle = []\n', 1)
    open('Cargo.toml', 'w').write(t)

# Rattle'ın tip çıkarımı "bir sınırın önerip zorlamadığı tipleri" henüz desteklemiyor: aynı anlamdaki açık yazım.
def degistir(path, eski, yeni):
    t = open(path).read()
    if yeni not in t:
        assert eski in t, (path, eski)
        t = t.replace(eski, yeni)
        open(path, 'w').write(t)
degistir('src/uint.rs', '        self.private_min(rhs)\n', '        <UInt<U, B> as PrivateMin<Ur, Compare<UInt<U, B>, Ur>>>::private_min(self, rhs)\n')
degistir('src/uint.rs', '        self.private_max(rhs)\n', '        <UInt<U, B> as PrivateMax<Ur, Compare<UInt<U, B>, Ur>>>::private_max(self, rhs)\n')
degistir('src/type_operators.rs', 'let mut acc = base.clone();', 'let mut acc = base; // rattle-tr: kayan sayı `Copy`; `clone()` ile aynı')
degistir('src/type_operators.rs', 'acc *= base.clone();', 'acc *= base;')
