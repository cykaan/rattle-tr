# quote (1.0.47) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle'da ölçüldü (22 Aralık 2026, yedinci ölçüm): derlenir (test henüz çalıştırılmadı). `Cow<T>` yalnız `Cow<str>` için.

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir; bağımlılığı `proc-macro2` de kanıtlı (24 Aralık 2026, yerel).
