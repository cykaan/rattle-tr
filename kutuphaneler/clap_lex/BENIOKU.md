# clap_lex (1.1.2) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle derleyicisiyle ölçüldü (23 Aralık 2026, onuncu ölçüm, yerel): derlenir (crate'in kendi içinde testi yok). `OsStrExt` Rattle'da `OsStrExt<'r>`: `&'r OsStr` için, yöntem çağrıları aynı. **Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir (23 Aralık 2026, yerel).
