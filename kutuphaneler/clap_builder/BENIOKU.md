# clap_builder (4.6.10) — Rattle sürümü

`rust2rattle port --ozellikler cargo,env,string` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, yerel): derlenir, 79 testi geçer. `snapbox`, `color_print` ve `unic_emoji_char` isteyen üç test modülü Rattle'da kapalı. Açık özellikler: varsayılanlar ile `cargo`, `env`, `string`; `unicode` ve `wrap_help` kapalı.

brug programıyla sınandı: yardım, hata ve öneri çıktılarının 16'sı Rust sürümüyle bayt bayt aynı.

Kanıtlanmadı: `Str` ve `OsStr`'ın `AsRef<Path>`'i elle sözleşme (`AsPath`'in `text`'i) ister; `.kanitli` hedefi yok.
