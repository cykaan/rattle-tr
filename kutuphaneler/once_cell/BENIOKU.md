# once_cell (1.21.4) — Rattle sürümü

`rust2rattle port` çıktısı. Kaynakta tek değişiklik: iki yazılmış `clone_from` `rattle` özelliğinde kapalı
(Rattle'da `clone_from` son hâlinde; varsayılanı aynı işi yapar). `parking_lot` ve `critical-section` kolları
varsayılanda kapalı olduğu için Rattle derlemesine girmez; Rattle'da `imp_std.rs` kullanılır.

Köprü yok. Rust'ta 117 test (kütüphane, bütünleşme, belge) özellik kapalı da açık da geçiyor. Rattle'da derleme
yeni mantıkla derlenmiş derleyiciyi bekliyor; `imp_std.rs`'in atomik işaretçi kuyruğu en olası takılma yeri.
