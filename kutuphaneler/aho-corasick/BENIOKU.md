# aho-corasick (1.1.5) — Rattle sürümü

`rust2rattle port` çıktısı; Rust'ta kod değişmedi, değişiklikler yalnız `rattle` özelliğinde:

- `Transition` yapısının `#[repr(packed)]`'i kalktı (Rattle'da paketleme yok; yalnız bellek düzeni).
- Dilimi kendi `Span`/`SmallIndex` tipiyle dizinleyen impl'ler kapalı; crate'in kendi 8 kullanımı impl'in
  gövdesiyle (`&x[span.range()]` gibi) yazıldı.

Rust'ta 163 testi iki yolda da geçiyor. Asıl regex zinciri: memchr → aho-corasick, regex-syntax → regex-automata → regex.
