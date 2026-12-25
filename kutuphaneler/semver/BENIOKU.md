# semver (1.0.28) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (25 Aralık 2026, yerel, derleyici 1dd4d95f8). Derlenir; kendi iç testi yok.

**Kanıtlandı**: `.kanitli` hedefi, serde_core ile birlikte, tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. (Daha önceki `.kanitli` hedefi eski araçtan kalmaydı, kanıtlanmamıştı.) Bu hedefte `Identifier` metni göstericinin baytlarına sıkıştırmaz, `String` tutar; `VersionReq` parçaları sırayla eklenip ters çevrilir.

Crate'in `tests/` klasöründeki 34 test bu hedefin ayarıyla Rust'ta geçti; Rattle'da koşmadı.
