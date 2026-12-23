# tinyvec (1.13.3) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, onuncu ölçüm, yerel): `alloc` özelliğiyle derlenir, 7 testi geçer. Rattle'da yalnız `usize` ile dizinlenir, aralık için `(*v)[..]`. **Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Kanıtlı hedefte hızlandırılmış `count`/`last`/`nth` yerine trait'in hazır yöntemleri kullanılır; `tiny_vec!` makrosunun gizli yardımcısı (`constructor_for_capacity`) yoktur (23 Aralık 2026, yerel).
