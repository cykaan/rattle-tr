# bytes (1.12.2) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok, elle değişiklik yok.

Gerçek Rattle derleyicisiyle ölçüldü (25 Aralık 2026, yerel). Derlenir, 3 iç testi geçer.

**Kanıtlandı**: `.kanitli` hedefi tanımsız davranış olmadığını Rattle'ın ispatlayıcısından geçirir. Bu hedefte `Bytes` ortak bir `Vec` ile aralıktır, `BytesMut` ise `Vec` ile başlangıç. `BufMut` boş belleği dışarı vermez, baytları kendisi yazar.

- Bu hedefte olmayanlar: `chunk_mut`, `advance_mut`, `set_len`, `spare_capacity_mut` ve `UninitSlice` kurucuları. `BufMut`'u kendisi uygulayan kod bu hedefte `r2r_put_part` yazar.
- Bölünen `BytesMut` parçayı kopyalar (hepsi alınıyorsa taşır). `try_unsplit` ikisi bitişikken de `Err` döner; `unsplit` içeriği yine doğru birleştirir.
- `from_owner` baytları kopyalar; sahip son parça gidene kadar yaşar.
- Boş parçalar asıl adresi taşımaz; `reserve` sonrası `capacity` farklı olabilir. `Take::chunks_vectored` sınırda kesilen dilimi bir sonraki çağrıya bırakabilir.

Crate'in `tests/` klasöründen 1027 test bu hedefin ayarıyla Rattle'da geçti, 17'si düştü. Düşenler yukarıdaki farkları ölçüyor: adres, tür boyu, tam kapasite, bölünme sonrası ortaklık, dilim sayısı. `Take` ve `Chain` içinde bu dilim sayısını sınayan iki test var. Kapalı yöntemleri kullanan ya da Rattle'da derlenmeyen 21 test çıkarıldı.
