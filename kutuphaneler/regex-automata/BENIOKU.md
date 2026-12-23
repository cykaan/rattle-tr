# regex-automata (0.4.19) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. Rust'ta denendi; gerçek Rattle'da ölçülmedi (deneme dalı).

- Dilimi crate'in kendi dizin tipleriyle (`StateID`, `PatternID`, `SmallIndex` …) dizinleyen impl'ler
  kapalı; crate'in kendi 18 kullanımı impl'in gövdesiyle yazıldı.
- Arama fonksiyonlarının gövdesinde tanımlanan `macro_rules! next_unchecked` yerel makro sayıldı.
- Varsayılanda kapalı `logging` özelliğinin `log` bağımlılığı Rattle derlemesine girmez (`debug!`/`trace!`
  `cfg` ile düşer).

Rattle'da olmayan test bağımlılıklarını (quickcheck, regex-test …) kullanan 3 test modülü Rattle derlemesinde
kapalı. Köprü yok. Rust'ta 208 kütüphane testi iki yolda da geçiyor. Zincir: memchr → aho-corasick,
regex-syntax → regex-automata → regex.

Gerçek Rattle'da ölçüldü (23 Aralık 2026, sekizinci ölçüm, derleyici 5398941b1): DERLENMİYOR: `meta/regex.rs`'te havuz tipinin sınırı (dalda çalışılıyor).
