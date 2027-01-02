# futures-task (0.3.34) — Rattle sürümü

`rust2rattle port` çıktısı; köprü yok.

Uyandırıcılar (`waker`, `waker_ref`, `WakerRef`, `noop_waker`) ve `FutureObj`/`LocalFutureObj` özgününde ham adres ve elle kurulmuş işlev
tablosuyla yazılı. Rattle'da yerlerine aynı arayüzü std'nin güvenli `Waker`'ı ve `Pin<Box<dyn Future>>` ile veren güvenli bir modül geçer
(`rust2rattle kural gorev`). Kanıt bu modül içindir, özgün `unsafe` kod için bir şey söylemez. Rust'ta özgün kod durur.

Doğrulama (2 Ocak 2027, yerel, derleyici 5fd9d5792; Bazel'de denenmedi): kütüphane ve 3 testi kanıtlı, testler Rattle'da geçiyor.
İkisi yeni, biri crate'in kendi testi.

Rattle'daki farklar:

- `waker_ref` `Arc`'ın sayacını bir artırır (özgünü artırmaz).
- `LocalFutureObj::into_future_obj` yok. Sabitlenmemiş `Box<dyn Future>` ve `&mut dyn Future`'dan kurulmaz, `Pin<Box<dyn Future>>`'dan
  kurulur. `UnsafeFutureObj` dışarıda uygulanamaz.
