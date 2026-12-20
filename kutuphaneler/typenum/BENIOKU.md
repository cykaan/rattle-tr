# typenum (Rattle için karşılık)

crates.io'daki [typenum 1.20.1](https://github.com/paholg/typenum)'in kopyası; lisansı değişmedi.
Kriptografi zincirinin temeli: typenum → hybrid-array → crypto-common, block-buffer → digest → sha2.

Asıl typenum `UInt<U, B>` için `U8`, `USIZE` gibi sabitleri tip parametrelerinden hesaplar
(`B::U8 | U::U8 << 1`). Rattle bir sabitin tip parametresine dayanmasına henüz izin vermiyor. Rattle
derlemesi (`rattle` özelliği) bunun yerine:

- **Sabitleri hazır yazar** (`src/rattle_consts.rs`): `consts`'taki her sayı (U0..U1024, ikinin ve onun
  kuvvetleri), onların ön ekleri ve çıkarma gibi işlemlerin ara sonucu olan baştaki sıfırlı biçimler
  (11 bite kadar). Değerler asıl hesapla aynıdır. `USIZE`/`ISIZE` 64 bit hedef içindir.
- **Genel impl'lere eksik sınırı ekler** (`where X: Unsigned`, 27 yerde): asıl derlemede bu sınır zaten
  her zaman sağlandığından davranış değişmez.

- **Tip çıkarımına açık yazım**: iki `min`/`max` çağrısı trait adıyla, kayan sayı `clone()` yerine kopya
  (Rattle bir sınırın önerdiği ama zorlamadığı tipi henüz çıkaramıyor).

Üretim: `arac/uret.py` sabit dosyasını yazar, `arac/sinir.py` sınırları derleyicinin hatalarından ekler.
`rattle` özelliği kapalıyken kod asıl typenum'dur.

Sınır: listede olmayan bir sayı (ör. iki büyük sayının çarpımı) Rattle derlemesinde `Unsigned` değildir.

Doğrulama: Rattle'da derleniyor ve kendi 19 iç testi geçiyor. Rust'ta (`rattle` açık) typenum'un 19 iç testi, hybrid-array'in 69, block-buffer'ın 17 ve sha2'nin
16 testi geçiyor. typenum'un `tests/generated.rs`'i listede olmayan sayılar kullandığı için derlenmiyor.
