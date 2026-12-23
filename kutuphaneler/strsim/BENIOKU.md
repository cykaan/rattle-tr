# strsim (Rattle için kopya)

crates.io'daki strsim 0.11.1, kodu değiştirilmeden. `rust2rattle check`: 0 engel, 0 not.
Dizeler arası benzerlik ölçüleri (Levenshtein, Jaro, Hamming…). Kendi testleri Rattle'da geçiyor.

20 Aralık 2026'da Rattle'ın kendi derleyicisiyle derlendi, kendi testleri geçti ve tanımsız davranış olmadığı kanıtlandı
(`rust2rattle port` + Bazel; ayrıntılar: github.com/cykaan/rattle-ready).

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir (23 Aralık 2026, yerel).
