# indexmap (2.15.0) — Rattle sürümü

`rust2rattle port --kismi` çıktısı: asıl [indexmap](https://github.com/indexmap-rs/indexmap)'in kendi kodu. Daha önce burada duran,
aynı adlı elle yazılmış küçük karşılığın yerine geçti. Köprü yok; `hashbrown` ve `equivalent` bu kayıttan gelir.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi):

- Kütüphane ve kanıtlı hedefte açık testleri kanıtlı (sözleşmesiz: tanımsız davranış yok). Rattle'da 97 test geçiyor.
- Rust'ta hiçbir şey değişmedi: kendi 140 iç testi geçiyor.
- Rattle yazımı ile özgünü Rust'ta yan yana 800.000 rastgele işlemle karşılaştırıldı: fark yok.

Rattle'da iki yer güvenli kodla yazılır (`rust2rattle kural cikar`), çünkü özgünü ham adresle çalışır: `get_disjoint_mut` dilimi
sırayla böler, `extract_if` kuyruğu `split_off` ile ayırır (bir bellek ayırması fazladan, sonuç aynı).

Rattle'da olmayanlar:

- `Slice` tipi ve onu veren yöntemler (`as_slice`, `get_range`, `into_boxed_slice`, `select_nth_unstable` ailesi, `is_sorted` ailesi,
  aralıkla dizinleme `map[1..3]`). `Slice`'ın son alanı boyutsuz; Rattle'da boyutsuz yapı yok. 140 testten 43'ü bu yüzden ya da
  aşağıdaki nedenlerle orada kapalı.
- Arama türü `str` olamaz: `map.get("x")` yerine `map.get(&"x")`. Anahtarı `String` olan haritada `String` ile aranır.
- `rayon`, `serde`, `borsh`, `arbitrary`, `quickcheck`, `sval` özellikleri denenmedi.

Kanıtlı hedefte yineleyicilerin `count`, `nth`, `last` ve `nth_back`'i trait'in kendi yöntemidir (sonuç aynı, daha yavaş); ham adresleri
karşılaştıran bir test (`occupied_entry_key`) orada kapalı.
