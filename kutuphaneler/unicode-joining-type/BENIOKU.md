# unicode-joining-type (1.0.0) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (24 Aralık 2026, yerel): derlenir, 2 testi geçer.

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Büyük tablosu (`JOINING_TYPE_BLOCKS`, 19.712 öğe) yalnız kanıtlı hedefte parçalara bölünür, çünkü ispatlayıcı en çok 10.000 öğelik sabit alır. Bölünmüş hâl, 1.112.064 karakterin hepsinde aslıyla aynı sonucu verdi (Rust'ta denendi).
