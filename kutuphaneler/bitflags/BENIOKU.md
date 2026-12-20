# bitflags (2.13.2) — Rattle sürümü

Kütüphane kodu değişmedi. Rattle yalnız ASCII adları okuduğu için testlerdeki Çince adlı `TestUnicode` bayrak türü
ve onu kullanan dört sınama satırı çıkarıldı (`src/tests.rs`, `src/tests/from_name.rs`, `src/tests/parser.rs`);
geri kalan bütün iç testler duruyor. Varsayılan özelliklerle (serde ve arbitrary yok) derlenir.
