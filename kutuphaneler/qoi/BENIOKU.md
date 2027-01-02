# qoi (0.4.1) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Hiçbir parçası kapalı değil.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): kütüphane kanıtlı. Crate'in iç testi yok. Rastgele 60 görüntü (3 ve 4 kanallı)
Rattle'da sıkıştırılıp açıldı: sıkıştırılmış ve açılmış baytlar özgün sürümünkiyle aynı, yarım dosya hata verdi.

Rattle'daki fark: dört işlevde `where [u8; N]: Pod` şartı yazılmaz; kayıttaki bytemuck'ta her boy için zaten var.
