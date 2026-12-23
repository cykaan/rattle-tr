# idna_mapping (1.1.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir (kendi testi yok).

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Büyük tablosu (`STRING_TABLE`, 13 KB) yalnız kanıtlı hedefte parçalara bölünür, çünkü ispatlayıcı en çok 10.000 öğelik sabit alır. Bölünmüş hâl, 1.112.064 karakterin hepsinde aslıyla aynı sonucu verdi (Rust'ta denendi).
