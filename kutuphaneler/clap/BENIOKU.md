# clap (4.6.10) — Rattle sürümü

`rust2rattle port --ozellikler cargo,env,string` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, yerel): derlenir (kendi testi yok; `clap_builder`'ı dışa açar). `#[derive(Parser, Args, Subcommand, ValueEnum)]`'ı `rust2rattle port` projede düz Rust'a açar; Rattle'da türetme makrosu yoktur.

**Kanıtlandı** (24 Aralık 2026, yerel): `.kanitli` hedefi, altındaki bütün crate'lerle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir.
