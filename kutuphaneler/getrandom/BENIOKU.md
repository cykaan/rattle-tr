# getrandom (0.4.4) — Rattle sürümü (ince katman)

Asıl getrandom Linux'ta rastgele baytları kendi yazdığı ham sistem çağrısıyla (`asm!`) ve başlatılmamış bellek
dilimleriyle (boyutsuz tipe ham işaretçi) alıyor; Rattle'da ikisi de yok. Rattle derlemesi ayrı bir kökten yapılır:
`src/rattle_lib.rs`. Aynı arayüzü (`fill`, `u32`, `u64`, `Error`, `SysRng`, `rand_core`) Rattle std'nin kanıtlı
`std::os::linux::getrandom` sarmalayıcısı üstüne kurar (`src/rattle_sys.rs`): Linux'un `getrandom(2)` çağrısı,
bayraksız; kısa okuma ve `EINTR` döngüyle tamamlanır. Yarı-rastgele yedek yok: çağrı başarısızsa hata döner.
Hata tipi asıl `src/error.rs`'tir (değişmedi).

Eksik: `fill_uninit` (başlatılmamış dilimden `&mut [u8]` yapmak boyutsuz ham işaretçi ister).

Rust'ta sınama: `cargo test --lib --features rattle-dene rattle` — Rattle kökü `rattle_dene` alt modülü olarak
derlenir, sistem çağrısı orada `/dev/urandom`'dan okur (`src/rattle_sys_dene.rs`); 5 test geçiyor. Asıl crate'in
Rust testleri değişmeden geçiyor. Rust derlemesi için `build.rs` ve `README.md` (belge `include_str!`) duruyor.

Rattle'da derleme yeni mantıkla derlenmiş derleyiciyi bekliyor. Bununla `rand`'ın `getrandom` engeli kalkar.
