# phf_shared (0.14.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Varsayılan özelliklerle (`ptrhash`, `unicase`, `uncased` kapalı).

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): kütüphane ve testleri kanıtlı, 5 testin 4'ü Rattle'da geçiyor.

Rattle'daki farklar (`rust2rattle kural odunc`):

- Trait'in bağımsız değişkeni `str` ya da dilim olamaz. `PhfBorrow<str>` orada `PhfBorrowStr`, `PhfBorrow<[T]>` ise `PhfBorrowSlice<T>`; `PhfEq` de öyle.
- Aranan anahtar için yeni bir trait var: `PhfQuery<K>` (`&str`, `&[T]`, `&T`).
- Kapalı test: `&'static str` tutan demeti daha kısa ömürlü demetle aramak orada derlenmiyor.
- `&[u8]` gibi belirli dilimlerin başvurusu `FmtConst` değil. Bu trait'i yalnız tablo üreten kod kullanır.
- `i8` ve `bool` dilimlerinin baytları karma alınmadan önce kopyalanır.
