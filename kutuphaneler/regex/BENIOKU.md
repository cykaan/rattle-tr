# regex (Rattle için: regex-lite, `regex` adıyla)

Asıl [regex](https://github.com/rust-lang/regex) yaklaşık 156 bin satır (regex-syntax, regex-automata,
aho-corasick) ve aho-corasick'te 200'ü aşkın `unsafe` var. Aynı yazarların
[regex-lite](https://github.com/rust-lang/regex/tree/master/regex-lite) 0.1.9'u aynı arayüzü sunuyor,
9.500 satır, bağımlılığı yok, `unsafe`'i yasaklıyor (`#![forbid(unsafe_code)]`). Bu klasör onun `regex`
adlı kopyası: `[patch.crates-io]` ile verildiğinde `regex = "1"` isteyen crate'ler bunu alır
(sürüm 1.99.0 bu yüzden).

Değişenler: paket ve kütüphane adı `regex`; `std` özelliği `Regex`'i açar (regex'teki gibi); regex'in
özellik adları (`unicode`, `perf`, ...) etkisiz olarak var; `rattle` özelliğinde önbellek havuzu
`UnwindSafe` istemiyor (Rattle'da o otomatik değil) ve `caps[i]` / `caps["ad"]` indekslemesi yok
(Rattle'da `Index::Output` boyutlu olmalı, `str` olamaz; yerine `caps.get(i)` / `caps.name("ad")`); yineleyicilerin `count` kısayolu yok (Rattle'daki
`Iterator::count` sözleşmesini varsayılanı karşılıyor). Kanıtlı derlemede (`regex.kanitli`, `rattle-kanit`) kapanışla değiştirme
(`re.replace_all(s, |caps| ..)`) yok: gizli `for<'a>`'yı Rattle'ın kanıtlayıcısı henüz karşılayamıyor.
`rust2rattle port`, regex kullanan projelerdeki
`caps[..]` yazımlarını kendisi `caps.get(..)`/`caps.name(..)`'a çevirir. `rust2rattle check`: 0 engel, 0 not.

regex'ten farkı (regex-lite'ın kendi sınırları): `regex::bytes` ve `RegexSet` yok; Unicode sınıfları
(`\p{...}`) yok, `\w`/`\d`/`\s` yalnız ASCII; asıl regex'ten yavaş (yalnız PikeVM).

Doğrulama: regex-lite'ın 65 birim testi ve regex deposunun ortak test verisiyle çalışan entegrasyon
testleri (83 + 4) bu adla, `rattle` özelliğiyle de geçiyor. env_filter (env_logger'ın filtresi)
51/51 test, asıl regex'le olduğu gibi.
