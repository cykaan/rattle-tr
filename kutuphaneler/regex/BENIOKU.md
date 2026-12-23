# regex (1.13.2) — gerçek regex, Rattle sürümü

`rust2rattle port` çıktısı. regex'in kendi kaynağında hiçbir değişiklik yok; Rattle'a özel değişiklikler
alt crate'lerde (`rattle` özelliği altında): aho-corasick, regex-syntax, regex-automata (her birinin
BENIOKU'suna bakın). Köprü yok.

Zincir: memchr → aho-corasick, regex-syntax → regex-automata → regex.

Rust'ta lib testleri (7) ve alt crate'lerin testleri (aho-corasick 163, regex-syntax 149,
regex-automata 208) port edilmiş ve asıl hâlde aynı geçiyor. Rattle'daki derleme/test yeni mantıkla
derlenmiş derleyici gelince yapılacak (bkz. `notlar/YOL_HARITASI.md`).

Eski regex-lite kopyası `../regex-lite` altında duruyor; gerçek regex Rattle'da doğrulanınca kaldırılabilir.

Gerçek Rattle'da ölçüldü (23 Aralık 2026, sekizinci ölçüm, derleyici 5398941b1): DERLENMİYOR: regex-automata'yı bekliyor.
