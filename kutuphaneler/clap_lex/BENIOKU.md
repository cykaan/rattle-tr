# clap_lex (1.1.2) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok. OsStr uzantı trait'i Rattle'da &OsStr için (yalnız Rattle'da: Rust'ta genel impl'le çakışıyor). Rattle std'de OsStr::from_encoded_bytes_unchecked gerekiyor (rattle-tr, Rattle'da denenmedi).

Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor.
