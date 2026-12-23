# tinyvec (1.13.3) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, onuncu ölçüm, yerel): `alloc` özelliğiyle derlenir, 7 testi geçer. Rattle'da yalnız `usize` ile dizinlenir, aralık için `(*v)[..]`. Kanıtı (`.kanitli`) henüz denenmedi.
