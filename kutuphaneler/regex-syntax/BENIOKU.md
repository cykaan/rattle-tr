# regex-syntax (0.8.12) — Rattle sürümü

`rust2rattle port` çıktısı; kodu değişmedi (varsayılanda kapalı `arbitrary` özelliğinin kodu Rattle derlemesine girmiyor).
Rattle std'ye `char: TryFrom<u8>` eklendi. Rust'ta 149 testi geçiyor; Rattle'da (eski mantıkla) derlendi ve testi geçti.

Gerçek Rattle'da ölçüldü (23 Aralık 2026, sekizinci ölçüm, derleyici 5398941b1): derlenir, testleri geçer; `regex_syntax.kanitli` de kanıtlandı.
