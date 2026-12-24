# serde

rust2rattle `port` çıktısı, elle değişiklik yok. Rattle'da ölçüldü (24 Ara 2026, derleyici: bu depodaki, 32 GB'lık makine): Derlendi, `serde.kanitli` **kanıtlandı**. Çevrilen serde'de `Accept`/`Machine` özellikleri vardır: `Visitor` ile `Deserializer`, `Serialize` ile `Serializer` birbirini döngüyle çağırmaz, metotların davranışı aynıdır.
