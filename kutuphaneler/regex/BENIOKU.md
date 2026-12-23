# regex (1.13.2) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, dokuzuncu ölçüm): derlenir, 7 testi geçer. Bu asıl `regex`'tir (`bytes`, `RegexSet`, `\p{..}` dahil); önceki girdi regex-lite idi. Sınır: `caps["ad"]` ve `caps[1]` Rattle'da yazılamaz (`Index` metin döndüremez), yerine `caps.name("ad")` ve `caps.get(1)`. Kanıtı (`.kanitli`) henüz denenmedi.
