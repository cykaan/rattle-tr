# gix-trace (0.3.3) — Rattle sürümü

`rust2rattle port` çıktısı: yayımlanmış kod, tek satır değişmeden. Köprü yok.

**Yalnız izleme kapalıyken.** Varsayılan ayarda crate'in işlev ve makroları hiçbir şey kaydetmez; kanıt da bu boş hâli içindir. `tracing` ve
`forest` özellikleri `tracing` ister, Rattle'da yok. Öteki gix crate'leri buna bağlı olduğu için kayıtta.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): kütüphane kanıtlı. 7 iç testi `forest` özelliğinde, Rattle'da koşmadı.
