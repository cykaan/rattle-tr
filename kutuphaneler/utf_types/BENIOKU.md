# utf_types (1.0.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir, 6 testi geçer (`test_bytes` uzun sürer).

**Kanıtlandı** (24 Aralık 2026, yerel): `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir ve aynı 6 testi geçer. Bu hedefte dizi türleri baytlarını ayrıca taşır (`as_bytes` onları gösterir), yani boyları asıldan büyüktür, `Debug` çıktılarında bir alan fazladır; `as_str` sabit değildir.
