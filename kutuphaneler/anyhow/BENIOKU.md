# anyhow (1.0.105) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Derlenir, 3 iç testi geçer.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte `Error` ham gösterici ve elle kurulmuş işlev tablosu yerine `Box<dyn ..>` tutar: davranış aynı, boyu iki göz. Crate'in `tests/` klasöründen 64 test bu hedefle Rattle'da geçti; düşen üçü boyu sınayan iki test ile `Box<dyn Error + Send + Sync>` türünü `downcast` ile isteyen testtir (kanıtlı bir programda bunu isteyen kod da kanıttan geçmez).
