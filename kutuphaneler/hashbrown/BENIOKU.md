# hashbrown (0.17.2) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Tamamen otomatik (elle satır yok). Rattle'da: `control::group`'ta komutsuz `generic` tarama (`cfg_select!` açıldı, `rattle` kolu), yedi yazılmış `clone_from` kapalı, `allocator-api2` özelliği kapalı (Rattle'da yok; kendi ayırıcı arayüzü), Rattle'ın özellikleriyle derlenmeyen iki test içe aktarması (`AllocError`) kapalı, `rand`/`bumpalo` kullanan test modülü kapalı. Karma için `../foldhash`. Rust'ta varsayılan özelliklerle 107, Rattle'ın özellikleriyle 37 kütüphane testi geçiyor.

Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor.
