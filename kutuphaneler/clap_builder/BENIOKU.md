# clap_builder (4.6.10) — Rattle sürümü

`rust2rattle port --ozellikler cargo,env,string` çıktısı; köprü yok. Tek elle değişiklik en alttaki `downcast_into`; kuralı rust2rattle'a eklenince o da araçtan gelecek.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel). Derlenir, 76 testi geçer (`snapbox`, `color_print`, `static_assertions` ve `unic_emoji_char` isteyen testler Rattle'da kapalı). Açık özellikler: varsayılanlar ile `cargo`, `env`, `string`; `unicode` ve `wrap_help` kapalı. brug programıyla sınandı: yardım, hata ve öneri çıktılarının 16'sı Rust sürümüyle bayt bayt aynı.

**Kanıtlandı**: `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Aynı 76 test bu hedefle de geçer. `Str` ve `OsStr`'ın `AsRef<Path>`'i bu hedefte yoktur; değer çözücülerin hata türü `'static` olmalıdır.

`AnyValue::downcast_into` değeri `Arc::downcast` ile almak yerine kopyalar (davranış aynı, fazladan bir `clone`): Rattle'ın std'si `Arc<dyn Any>::downcast`'i kanıtsız bırakır ve ona ulaşan bir programın bütünü kanıtlanamaz. Testlerinin teoremi de geçer.
