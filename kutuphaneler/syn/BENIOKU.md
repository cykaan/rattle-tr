# syn (3.0.10) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir (iç testi yok). **Kanıtlandı**: `.kanitli` hedefi.

Kanıtlı hedefin farkları:

- Simge dizisinde gezen `Cursor` ham gösterici değil, dilim ve sıradır. Dizi hiç bırakılmaz: her `TokenBuffer`'ın belleği program bitene kadar durur.
- Tek karakterlik simgelerin `span` kısayolu (`token.span`) yoktur; `token.spans[0]` durur.
- `proc-macro` ve `full` özellikleri Rattle'da kapalı.

Davranış, düz Rust'ta kanıtlı hedefin ayarlarıyla özgün syn'e karşı sınandı: 120 kaynak dosya, bozuk girdiler dahil, 433 bin satır çıktı aynı (`full` ile olan kısımda yalnız sınama kopyasında iki `span` satırı düzeltildi).
