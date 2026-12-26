# hybrid-array (Rattle için karşılık)

crates.io'daki [hybrid-array 0.4.16](https://github.com/RustCrypto/hybrid-array)'nın kopyası; lisansı
değişmedi. Kriptografi zincirinin bir halkası: typenum → hybrid-array → crypto-common, block-buffer → digest → sha2.

`rattle` özelliğinde (BUILD.bazel açar) Rattle'ın henüz desteklemediği üç şeyin yerine aynı işi yapan yazım:

- `U: ArraySize<ArrayType<T> = [T; N]>` sınırı (genel ilişkili tipe eşitlik): bu sınırla yazılmış `From`,
  `AsRef`, `Borrow`, `PartialEq` impl'leri her boy için ayrı yazılır (`sizes.rs`); `cast_*` fonksiyonları
  `[T; N]` yerine `U::ArrayType<T>` ile yazılır.
- `[T]: Index<I>` sınırı: `Index`/`IndexMut` impl'leri kapalı; dizinleme dilime dönüşerek yine çalışır.
  `ArraySize::ArrayType`'ta `Index<Range<usize>>` sınırı yok (Rattle'da dilimler aralıkla kendi yoluyla bölünür).
- Gövdesi `const fn` olmayan şeyler çağıran `const fn`'lerin `const`'suz ikizi var (`arac/constsiz.py` yazdı).

`rattle` kapalıyken kod asıl hybrid-array'dir. Doğrulama: Rattle'da derleniyor, kendi 11 iç testi geçiyor;
Rust'ta (`rattle` açık) 69 testinin hepsi ve sha2'nin 16 testi geçiyor.

26 Aralık 2026: sayıların değeri sabitten değil işlevden alınır (`N::USIZE` → `N::to_usize()`, `rust2rattle kural tipsayi`); typenum artık tablosuz ve kanıtlı. Kanıtlı derleme, Rattle'ın kanıt üreticisinde genel ilişkili tipli alanı (`Array(U::ArrayType<T>)`) bekliyor.
