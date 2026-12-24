# itertools (0.16.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Derlenir, 4 iç testi geçer.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. `tuples`, `tuple_windows`, `next_tuple`, `collect_tuple` açıktır. Bu hedefte olmayanlar: koşulu `Self`'e bağlı yöntemler (`map_ok`, `while_some`, `peeking_take_while`, `circular_tuple_windows` ..) ile `EitherOrBoth::insert_left`/`insert_right` ve onları çağıranlar. Crate'in `tests/` klasöründen 110 test bu hedefle Rattle'da geçti, düşen yok.
