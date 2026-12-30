# http-body-util (0.1.5) — Rattle sürümü

`rust2rattle port` çıktısı; elle yazılmış satır yok, köprü yok. Kanıtı 8b9a7bc90 ya da daha yeni bir derleyici ister.

Doğrulama (30 Aralık 2026, yerel): kütüphane ve testleri Rattle'da kanıtlı. Rattle'da 31 iç test, Rust'ta aynı kaynakla 32 iç
test ve 3 belge örneği geçiyor. Aradaki tek test (`src/util.rs`) panik sonrasını sınıyor; Rattle'da panik programı bitirir.

Bazel'de kütüphanenin ve testli hâlinin teoremi geçiyor, onu kullanan küçük bir program varsayımsız kanıtlanıyor. Yalnız
`http_body_util_kanitli_test` karar alamıyor: testler std'nin kanıtsız `dyn Error::downcast_ref`'ini çağırıyor.

Rust'taki kod olduğu gibi durur. Rattle ikizinde değişenler:

- **`BoxBody`, `UnsyncBoxBody`:** Rattle'da `Pin<Box<dyn Body>>` üstünden `size_hint` ve `is_end_stream` çağrılamıyor. Gövde önce
  kendi kutusunda sabitlenir, sonra küçük bir ara trait'le ikinci bir kutuya girer: bir bellek ayırma fazla, `unsafe` yok.
- **Eş zamansız testler** tokio yerine küçük bir yoklama döngüsüyle koşar; her `.await` yerinde beklenir.

Bilinen sınırlar:

- **Kanıtlı hedefte `BoxBody::new`, `UnsyncBoxBody::new` ve ikisinin `Default`'u `D: 'static, E: 'static` ister.** `boxed()` ve
  `boxed_unsync()` istemez. Kanıtsız hedefte ek koşul yok.
- **`From<Cow<'static, B>> for Full<D>`** Rattle'da yalnız `Cow<str>` ve `Cow<[T]>` için var.
- **`Debug` çıktısında** `map_frame`, `map_err`, `inspect_frame` ve `inspect_err` kapanışın tip adı yerine `F` yazar.
- `channel` özelliği tokio istediğinden Rattle'da yok.
