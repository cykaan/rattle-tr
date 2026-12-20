# toml_datetime (Rattle için kopya)

crates.io'daki toml_datetime 1.1.3+spec-1.1.0, kodu değiştirilmeden. `rust2rattle check`: 0 engel, 0 not.
TOML tarih/saat tipleri, varsayılan özellikleriyle (`alloc`, `std`; serde kapalı). Kaynakta testi yok.

20 Aralık 2026'da Rattle'ın kendi derleyicisiyle derlendi ve tanımsız davranış olmadığı kanıtlandı
(`rust2rattle port` + Bazel; ayrıntılar: github.com/cykaan/rattle-ready).
