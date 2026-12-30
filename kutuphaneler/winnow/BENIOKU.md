# winnow

rust2rattle `port` çıktısı, elle değişiklik yok. Rattle'da ölçüldü (22 Ara 2026, derleyici 5398941b1): Derlendi, `winnow.kanitli` kanıtlandı. Yalnız akış parçası (`stream`) açık: `parser`, `ascii`, `binary` Rattle'da derlenmiyor.

30 Aralık 2026'da `Stream::peek_finish` kanıtlı hedefte açıldı (derleyici ccba7e7df); bu hedefte kapalı yöntem kalmadı. Ona dayanan `toml_parser` ve `toml` da testleriyle yeniden kanıtlandı.
