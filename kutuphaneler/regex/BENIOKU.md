# regex (1.13.2) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir, 7 testi geçer. Bu asıl `regex`'tir (`bytes`, `RegexSet`, `\p{..}` dahil). Asıl test takımı (`tests/`, veri dosyalarıyla 56 test) düz Rust'ta kanıtlı hedefin ayarlarıyla da geçer. Sınır: `caps["ad"]` ve `caps[1]` Rattle'da yazılamaz (`Index` metin döndüremez), yerine `caps.name("ad")` ve `caps.get(1)`.

**Kanıtlandı**: `.kanitli` hedefi, altındaki regex-automata, regex-syntax, aho-corasick ve memchr ile ve testleriyle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir.
