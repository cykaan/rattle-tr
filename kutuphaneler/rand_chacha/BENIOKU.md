# rand_chacha (0.10.1) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir, 13 testi (bilinen sonuç vektörleri dahil) geçer. **Kanıtlandı**: `.kanitli` hedefi ve testlerinin teoremi.

Rattle derlemesinde ChaCha çekirdeği (`guts`) ppv-lite86'nın vektör türleri yerine düz `u32`'lerle hesaplanır: üretilen sayılar aynıdır, yavaştır; ppv-lite86'ya bağlanmaz.
