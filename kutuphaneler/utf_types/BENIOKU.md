# utf_types (1.0.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir, 6 testi geçer (`test_bytes` uzun sürer).

Kanıtlanmadı: ispatlayıcıda açık 28 yerden 19'u kapandı. Kalanlar türü bayt dizisi gibi gösteren beş işlev (`as_bytes`, `as_code_units`) ve onlara dayanan dört `as_str`; ham gösterici dönüşümü elle kanıt ister. `.kanitli` hedefi yok.
