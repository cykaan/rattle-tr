# cfg-if (Rattle için kopya)

crates.io'daki cfg-if 1.0.5, kodu değiştirilmeden. `rust2rattle check`: 0 engel, 0 not.
`cfg_if!` makrosu; getrandom, parking_lot_core ve birçok crate bununla platforma göre kod seçer.

20 Aralık 2026'da Rattle'ın kendi derleyicisiyle derlendi, kendi testleri geçti ve tanımsız davranış
olmadığı kanıtlandı (`rust2rattle port` + Bazel; ayrıntılar: github.com/cykaan/rattle-ready).
