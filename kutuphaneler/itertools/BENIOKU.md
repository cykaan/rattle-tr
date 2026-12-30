# itertools (0.16.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Derlenir, 4 iç testi geçer.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. `tuples`, `tuple_windows`, `next_tuple`, `collect_tuple` açıktır. Bu hedefte olmayanlar: `take_while_ref`, `set_from`, `EitherOrBoth::insert_left`/`insert_right` ve onları çağıran dört yöntem. Koşulu `Self`'e bağlı öteki 26 yöntem (`map_ok`, `while_some`, `peeking_take_while`, `into_group_map` ..) 30 Aralık 2026'da açıldı; derleyici ccba7e7df ile testleriyle kanıtlandı. Crate'in `tests/` klasöründen 110 test bu hedefle Rattle'da geçti, düşen yok.
