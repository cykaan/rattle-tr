# unicode-ident (Rattle için kopya)

[unicode-ident 1.0.24](https://github.com/dtolnay/unicode-ident)'ın kopyası; lisansı değişmedi.

Farkı: tabloların `#[repr(C, align(8/64))]` sarmalayıcıları düz yapı oldu (hizalama yalnız hız içindi; Rattle'da `repr(C)` yok, kod hizalamaya dayanmıyor).

Doğrulama: `rust2rattle check`: 0 engel. `tests/compare.rs` (başka Unicode kütüphaneleriyle karşılaştırma) orijinalde de kalıyor: o kütüphanelerin Unicode sürümü eski.

Rattle'da (rattle-tr derleyicisiyle) derlendi. Kanıt: `is_xid_start`/`is_xid_continue`'nun tablo dizini (`chunk * 64`) taşmaz demek için tabloların değer aralığını söyleyen bir sözleşme gerekiyor; o yazılmadı.
