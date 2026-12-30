# http-body-util (0.1.5) — Rattle sürümü

`rust2rattle port` çıktısı; elle yazılmış satır yok, köprü yok. ccba7e7df ya da daha yeni bir derleyici ister.

Doğrulama (30 Aralık 2026, yerel): kütüphane ve testleri Rattle'da kanıtlı. Rattle'da 31 iç test, Rust'ta aynı kaynakla 32 iç
test ve 3 belge örneği geçiyor. Aradaki tek test (`src/util.rs`) panik sonrasını sınıyor; Rattle'da panik programı bitirir.

Bazel'de (önceki hâliyle, derleyici 8b9a7bc90) kütüphanenin ve testli hâlinin teoremi geçiyor, onu kullanan küçük bir program varsayımsız kanıtlanıyor. Yalnız
`http_body_util_kanitli_test` karar alamıyor: testler std'nin kanıtsız `dyn Error::downcast_ref`'ini çağırıyor.

Rust'taki kod olduğu gibi durur. Rattle ikizinde değişen:

- **Eş zamansız testler** tokio yerine küçük bir yoklama döngüsüyle koşar.

Bilinen sınırlar:

- **Kanıtlı hedefte `BoxBody` ve `UnsyncBoxBody`'nin `Default`'u `E: 'static` ister.** Kanıtsız hedefte ek koşul yok.
- **`From<Cow<'static, B>> for Full<D>`** Rattle'da yalnız `Cow<str>` ve `Cow<[T]>` için var.
- **`Debug` çıktısında** `map_frame`, `map_err`, `inspect_frame` ve `inspect_err` kapanışın tip adı yerine `F` yazar.
- `channel` özelliği tokio istediğinden Rattle'da yok.
