# foldhash (0.2.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir. Kendi iç testi yok; belge testlerinin 4'ü düz Rust'ta üç ayarla da geçer, durumların farklı ve kararlı olduğu Rattle'da ayrıca denendi.

**Kanıtlandı**: `.kanitli` hedefi, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. O hedefte tohumlar yığın adresinden değil std'nin `RandomState`'inden gelir (daha az tahmin edilir, üretmesi biraz daha yavaş), küresel tohum bir `OnceLock`'tadır. Karmanın kendisi aynıdır: `FixedState` sonuçları değişmez.
