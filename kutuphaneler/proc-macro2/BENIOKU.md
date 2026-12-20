# proc-macro2 (1.0.107) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Derleme betiğinin bu makinedeki 3 `cfg` ayarı `rattle` özelliğine bağlandı; `CStr` impl'leri Rattle'da `&CStr` için. (Rattle'da derleyici eklentisi yok: crate, derleyiciye bağlanmadan çalışan kendi kolunu kullanır.)

Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor.
