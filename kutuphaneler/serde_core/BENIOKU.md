# serde_core (1.0.230) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Elle yazılmış sürümün (rattle_ek.rs ve düzenlemeler) yerini aldı: genel Cow/Box impl'leri biçimlere ayrıldı (inek), crate_root! açıldı, dyn impl'i referansa taşındı. serde_json çıktıları asıl serde'yle aynı (17 yazma, 5 okuma örneği).

Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor.
