# aho-corasick (1.1.5) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (26 Aralık 2026, yerel): derlenir, 130 testi geçer. Vektörlü (Teddy) arama Rattle'da kapalı, sonuç aynı, hız düşük.

**Kanıtlandı**: `.kanitli` hedefi, testleriyle birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. O hedefte hiç çağrılmayan iç kod (vektörlü aramanın artığı) kapalıdır, bayt karşılaştırması dilimledir.
