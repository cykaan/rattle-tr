# quote (1.0.47) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Gerçek Rattle'da ölçüldü (22 Aralık 2026, yedinci ölçüm): derlenir (test henüz çalıştırılmadı). `Cow<T>` yalnız `Cow<str>` için.

Kendi kodu ispatlayıcıdan geçer, ama `proc-macro2` henüz kanıtlanmadığı için `.kanitli` hedefi yok (23 Aralık 2026, yerel).
