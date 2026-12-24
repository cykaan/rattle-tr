# proc-macro2 (1.0.107) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir (içinde Rattle'da koşacak testi yok; Rattle'da kullanılan kodla Rust testlerinin sonucu aslıyla aynı).

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. `take_inner` Rattle'da alanı `ptr::read` yerine `mem::replace` ile alır.
