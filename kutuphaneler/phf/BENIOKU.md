# phf (0.14.0) — Rattle sürümü

`rust2rattle port` çıktısı; özgününde de `unsafe` yok. `macros` özelliği kapalı: `phf_map!` bir proc makro, Rattle'da yok. Tablo `phf_codegen` ile
üretilir ya da makronun açılmış hâli yazılır.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): kütüphane kanıtlı. Crate'in testi yok. `phf_codegen`'in ürettiği dört tablo
(3000 metin, 2000 sayı, 1000 bayt dizisi, 26 harf) Rattle'da arandı: olan her anahtar bulundu, olmayanlar bulunmadı.

Rattle'daki fark: aramada anahtar değer olarak verilir (`get<Q: PhfQuery<K>>(&self, key: Q)`). `map.get("a")` ve `map["a"]` aynı yazılır.
