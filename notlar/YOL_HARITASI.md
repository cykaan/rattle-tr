# Yol haritası — kütüphaneler, rust2rattle ve platformlar (Sohbet B)

Derleyici/mantık işi (leads_back, yakıt) Sohbet A'nın; bkz. `CALISMA_DURUMU.md` ve `leads_back_brief.md`.
Bu dosya kütüphane tarafının sırası. Durum: 2026-12-20.

## Şimdi (yeni mantıklı yedek gelince)

1. **Yeni mantıkla yeniden sınama.** Sohbet A'nın `rattle-derleme-75fb57280` yedeğinden bir CPX42 aç, `git pull`
   (kütüphane `.rt` değişiklikleri derleyici kurmadan gelir). Kanıtlanan 10 kütüphane (bitflags, itoa, percent-encoding,
   scopeguard, shlex, lazy_static, cfg-if, strsim, equivalent, toml_datetime), slab, semver ve bugün "girer" olan
   either ile form_urlencoded yeniden denenir.
2. **Kripto zincirinin kanıtı.** typenum'un sözleşme denetimi 16 GB'a sığmıyor (32 GB takasla da öldü). Paylaşımlı
   çekirdek kotası (21) boşalınca CPX62 (32 GB); kanıtlı hedefler `kanit-denemesi` dalında hazır. Sığmazsa typenum'un
   hazır sabitlerini (`arac/uret.py`, `GENIS=11`) zincirin gerçekten kullandığı boyutlara indirmek.

## Asıl regex (regex-lite yerine)

Durum (20 Ara): zincirin tamamı `kutuphaneler/` altında, hepsi köprüsüz port edildi; Rust'ta testler port
edilmiş ve asıl hâlde aynı geçiyor. **Rattle'da derlemesi yeni mantıkla derlenmiş derleyiciyi bekliyor.**

| Parça | Durum |
|---|---|
| memchr | kayıtta, kanıtlı |
| aho-corasick 1.1.5 | port, köprüsüz; 163 test (Rust). `repr(packed)` rattle'da kalkar, dizin impl'leri gömülü |
| regex-syntax 0.8.12 | port, köprüsüz; 149 test (Rust); Rattle'da eski mantıkla derlendi + test geçti |
| regex-automata 0.4.19 | port, köprüsüz; 208 test (Rust). Fn içi `macro_rules!` ve kapalı `log` artık engel değil |
| regex 1.13.2 | port, kaynağında değişiklik yok; 7 lib testi (Rust) |

`kutuphaneler/regex` artık gerçek regex; eski regex-lite kopyası `kutuphaneler/regex-lite` (hedef adı hâlâ
`regex`), gerçek regex Rattle'da doğrulanınca kaldırılabilir.

Sıra: yeni anlık görüntüyle `bazel test //aho-corasick/... //regex-syntax/... //regex-automata/... //regex/...`
→ çıkan Rattle hatalarına (std boşlukları) çözüm → sonra `.kanitli` hedefleri (uzun iş: aho-corasick'te 200+ `unsafe`).

## serde'nin eksik impl'leri

Durum (20 Ara): `kutuphaneler/serde_core/src/rattle_ek.rs` — yalnız `rattle` özelliğinde derlenen Rattle biçimleri.
Rust'ta `--features rattle` ile derleniyor (impl'ler çakışmıyor) ve serde_json ile 20 durumda (yazma + okuma,
hata mesajları dahil) asıl serde 1.0.230 çıktısıyla birebir aynı. **Rattle'da derlenmesi yeni derleyiciyi bekliyor.**

| Asıl impl | Rattle biçimi |
|---|---|
| `Serialize for Path / CStr / OsStr` | `&'a Path`, `&'a CStr`, `&'a OsStr` için (Rattle'da `RefPath` …) |
| `Serialize for OsString` | doğrudan (`as_os_str()` üzerinden) |
| `Deserialize for &'a Path` | `Path::new` ile, ayrı ziyaretçi |
| genel `Cow<'a, T: ?Sized + ToOwned>` (yazma + okuma) | `Cow<str>`, `Cow<[T]>`, boyutlu `Cow<T>`, `Cow<Path>`, `Cow<OsStr>` ayrı ayrı |
| `Box<CStr>`, `Box<OsStr>` | Rattle kütüphanesine `BoxCStr`/`BoxOsStr` eklendi (aşağıda); serde'de okuma açık, yazma `rattle_ek`'te |
| `Display for dyn Expected` | `&dyn Expected` için var; kalır |

**Rattle kütüphanesine eklenen `Box<OsStr>` / `Box<CStr>`** (`rattle/library/std/src/ffi/boxed.rt`): `BoxPath`'in
kalıbıyla `BoxOsStr` (değişmez bayt dilimi) ve `BoxCStr` (içinde `CString`; sıfır değişmezi onda kanıtlı). `OsStr`/`CStr`
tanımlarına `#[form_in(Box, ..)]`, `OsString::into_boxed_os_str`, `CString::into_boxed_c_str`. Derleyiciye dokunulmadı.
Sınama: `rattle/tests/library/paths/boxed_text.rs` (beklenen çıktı rustc'nin). Riskler: std kanıtlı olduğu için yeni
sözleşmelerin (`ensures`, `ghost .._gives`) kanıttan geçmesi gerekiyor; geçmeyen olursa önce sözleşme sadeleştirilir
(ör. `Borrow`/`ToTarget` impl'leri çıkarılır), sonra gerekirse `proofs/` altında elle kanıt.

Rattle'da çıkabilecek riskler: `match self { Cow::Borrowed(..) }` kalıbı ve `Cow<T>` ile `Cow<str>` impl'lerinin
Rattle'ın çakışma denetiminde ayrışması (lehçe belgesine göre ayrı tipler).

## rust2rattle'ın otomatik kuralları (bugün eklendi)

Denetimsiz UTF-8 → denetimli; ASCII dışı adlı test kodu ayıklanır; yazılmış `clone_from` kapanır; yalnız
`debug_assert!` için ham işaretçi kapanır; makroyla `str/Path/OsStr/CStr` trait argümanı kapanır.
`static mut` (log): elle Rattle sürümü yazıldı (`kutuphaneler/log`, `OnceLock`; Rust'ta 59 test iki yolda da
geçiyor, uyum denetimi 0 engel). Köprü gerektiren üçü de bitti (20 Ara): once_cell (köprüsüz port), base64 (SIMD özelliği Rattle'da kapalı),
hashbrown (komutsuz `generic` tarama + Rattle sürümü yazılan `foldhash`). Hepsi Rust'ta sınandı; Rattle'da
derleme yeni anlık görüntüyü bekliyor.

## Windows

Ayrı sohbet (Sohbet C) ve özel repo: `cykaan/rattle-windows` (görev: `GOREV.md`). Aşağısı özet.

Rattle yalnız x86-64 Linux'u destekliyor ve bu bir eksik değil, tasarım: derleyicinin kanıtı x86 ile Linux'un
biçimsel modeline dayanıyor (`rattle/logic/linux`, `docs/THREAT_MODEL.md`).

1. **WSL2 (hemen):** Windows'ta WSL2 içinde Ubuntu; Rattle ve rust2rattle olduğu gibi çalışır, çıkan programlar
   WSL2'de çalışır. Yapılacak: Türkçe kurulum rehberi + tek komutluk kurulum betiği. Kanıt aynen geçerli
   (gerçekte Linux çekirdeği).
2. **Windows'ta çalışan program üretmek (araştırma):** Windows çekirdek çağrılarının (dosya, iş parçacığı,
   `WaitOnAddress`) biçimsel modeli, PE dosya çıktısı ve std'nin `os::windows` katmanı. Mantıkta yeni bir model
   demek; Sohbet A'nın alanına girer ve aylar sürer. Önce 1, sonra karar.

## İlk 100'ün "yakın" ve "çok engelli" 34'ü, yeni araçla (20 Ara)

Köprüsüz giren 10: hashbrown, once_cell, regex-automata, aho-corasick, either, form_urlencoded, semver, slab,
smallvec, proc-macro2 (hepsi `kutuphaneler/`'de). Elle yazılmış Rattle sürümü: log, foldhash.
Köprü parçasıyla giren 5 (köprüler otomatik kurala çevrilecek; 21 Ara itibarıyla anyhow köprüsüz giriyor): anyhow (1), clap_lex (2), serde_json (5), thiserror (1), winnow (1).
Dilin sınırına takılanlar: crossbeam-utils (`const fn` içinde `union`), lock_api (üreteç parametresine bağlı sabit),
quote ve heck (dilime/`str`'ye ilişkili tipli trait impl'i), itertools/getrandom/bytes (boyutsuz tipe ham işaretçi).
İşletim sistemi bağı: parking_lot_core (futex; Rattle'ın `os::linux`'una elle bağlanmalı), parking_lot, rand (getrandom).
Büyük: time (175), syn (12), zerocopy (26), rustls (18), http (7), generic-array (7), tracing(-core).

### Dil sınırları için seçilen yol (20 Ara)

Dil genişletme incelendi: derleyici ~1 milyon satır ve kendisi kanıtlı; en küçük aday (üreteç parametresine bağlı
sabit) bile "aktarılan sabit" kavramını değiştirmeyi gerektiriyor, o da 16 dosyadan (tip denetimi, ödünç denetimi,
sabit hesaplama, kanıt üretimi) geçiyor; `union` ve boyutsuz ham işaretçi `rattle/logic`'in bellek modeline dokunuyor.
Şimdilik ertelendi; engel sayımı (aşağıdaki 3. adım) hangi özelliğin kaç kütüphaneyi tıkadığını gösterince yeniden bakılacak.
1. Kısmi taşıma (`rust2rattle port --kismi`) yapıldı: itertools ve crossbeam-utils girdi (kayıtta); lock_api köprüyle giriyor.
   getrandom ve bytes için uygun değil (çekirdek kapanıyor).
2. ~~getrandom için ince katman~~ — elle katman kaldırıldı (21 Ara): getrandom artık otomatik (aşağıya bakın).

### Sıradaki işler (kullanıcıyla kararlaştırılan sıra, 20 Ara)

1. ~~chacha20 zinciri~~ — yapıldı (21 Ara): chacha20 (`rng`, yazılım yolu) ve rand köprüsüz girdi (kayıtta).
2. **Makroların çeviri sırasında genel açılması**: derive/proc makroları Rust derleyicisinin açılmış çıktısıyla
   (`cargo expand` gibi) port anında düz koda çevirmek; bugün yalnız thiserror ve serde türetmeleri açılıyor.
3. **Engel sayımı**: ilk 100'deki engelleri türe göre saymak; hangi dil özelliği kaç kütüphaneyi tıkıyor.
4. **Dil genişletme denemesi (sınırlı)**: sayım gerekçe verirse en küçük özellik (üreteç parametresine bağlı
   sabit) — en fazla ~1 hafta / ~15 derleme turu; önce diğer sohbetle sunucu ve derleyici planı konuşulur.
   Tahmini sunucu maliyeti ~€10–25 (CCX33 ≈ €0,19/saat); asıl bedel zaman ve Anthropic sürümleriyle birleştirme yükü.
5. Köprü parçaları kurala çevrilecek (elle yazılmayacak): clap_lex (2), serde_json (6), thiserror (1), winnow (1), lock_api. anyhow artık köprüsüz.
6. Yeni anlık görüntü gelince: bütün yeni kütüphaneleri ve `Box<OsStr>`/`Box<CStr>`'yi Rattle'da derleme/kanıt.

## Sonraki tur: elle yapılanları otomatikleştirmek (kullanıcının hedefi, 21 Ara)

Hedef: bir Rust projesini elle dokunmadan Rattle'a geçirmek. Kural (kullanıcı, 21 Ara): **elle yazılan kütüphane
olmayacak** — platforma bağlanan kütüphaneler (getrandom, lazy_static) dahil her şey otomatik kurala çevrilir.
Bugüne kadar elle yapılanlar ve her birinin kuralı:

| Elle yapılan | Kütüphane | Otomatik kural adayı |
|---|---|---|
| `static mut` küresel → `OnceLock` | log | "tek kez yazılan küresel" kalıbı (`static mut X` + durum bayrağı) → `OnceLock` |
| Adres/`UnsafeCell` ile küresel tohum → `OnceLock` + `RandomState` | foldhash | aynı kalıp; adresi sayıya çevirme → bilinen entropi kaynağı |
| Ham işaretçiyle 8 bayt okuma → dilim + `from_ne_bytes` | foldhash `load` | `ptr.add(o).cast::<uN>().read_unaligned()` kalıbı → güvenli okuma |
| Ham `asm!` sistem çağrısı → Rattle std `os::linux` | getrandom | yapıldı (`sistem`: `__NR_<ad>` + yazmaçlar → std'nin açık sarmalayıcısı; işaretçi+uzunluk → dilim) |
| `ManuallyDrop`/`ptr::read` → `Option` yuvası | scopeguard | "drop'ta bir kez taşınan değer" kalıbı |
| `from_utf8_unchecked` → denetimli | shlex, percent-encoding | yapıldı (rust2rattle `utf8_checked`) |
| Üreteç parametresine bağlı sabit → `OnceLock` modülü | lazy_static | yapıldı (`sabit`: `const INIT` → `const fn __r2r_INIT()`, makro gövdeleri dahil) |
| Test amaçlı içe aktarmanın koşulu | hashbrown `AllocError` | kısmi taşımanın derleyici-hatası döngüsü testlere de (yapıldı) |
| Path/OsStr/CStr/Cow impl'leri | serde_core `rattle_ek` | yapıldı kısmen (`impl .. for &OsStr` ikizi); `Cow<T>` biçimleri için kural |
| typenum, digest, sha2 düzenlemeleri | kripto zinciri | sabit-üreteç / `CtOutWrapper` kalıpları incelenecek |

**Durum (21 Ara):** kayıtta elle yazılmış kütüphane kalmadı. log, foldhash, scopeguard, lazy_static ve getrandom'ın
elle sürümleri otomatik çıktılarla değiştirildi; hashbrown ve rand zaten otomatikti. Rust'ta iki yolda sınandı:
log 59 test, lazy_static 9, getrandom 20 (Rattle özellikleriyle), rand 14 (Rattle modu). getrandom için eklenen
kurallar: Rattle'ın `cfg` tablosunun birebir kopyası (bilinmeyen `cfg` kapalı), `target_env`'in Rattle'ınkine
sabitlenmesi (Rust da Rattle'ın seçeceği `linux_raw` arka ucunu derler), kapalı modülün yalnız ondan bildirilen alt
modüllerinin de kapanması, `asm!` sistem çağrısının std sarmalayıcısına çevrilmesi (Rust denetimleri `--cfg r2r_rustc`
ile asıl `asm!`'i görür). Rattle'da derleme/kanıt yeni anlık görüntüyü bekliyor.

serde_core da otomatik (21 Ara): genel `Cow`/`Box` impl'leri Rattle biçimlerine ayrılıyor (`inek`), modül tanımlayan
makrolar port sırasında açılıyor (`acici`, küçük `macro_rules!` yorumlayıcısı), `impl .. for dyn X` referansa
taşınıyor, Rattle hedefinde kapalı üyeler (`#[cfg(windows)]`) engel sayılmıyor. serde_json çıktıları asıl serde'yle
22 örnekte birebir aynı.

Kalan elle iş — gerçek Rattle derleyicisinin geri bildirimini istiyor (Rust'ta görünmüyor):
- serde `private/ser.rs`: `&str` değeri `T: ?Sized` genel parametreye gidince `T = str` oluyor; Rattle bunu
  reddediyor → `Ad(&str)` sarmalayıcısı. Kural adayı: rust-analyzer'la tip çıkarımı, `T = str`/dilim olan
  çağrıları sarmalayıcıya çevirmek.
- serde `private/de.rs`: genel yardımcı fonksiyonda `&visitor` → `&dyn Expected` kanıtlanamıyor, trait metodunda
  kanıtlanıyor → yardımcı çağıranlara açıldı. Kural adayı: Rattle hatası gelince yardımcıyı satır içine almak.
- Kripto zinciri düzenlemeleri (typenum, digest, sha2).
Bunlar için asıl gereken: port döngüsünün Rattle derleyicisinin hatalarını da okuması (yedek gelince kurulacak).

Sıra önerisi (ilk hâli): önce en çok tekrar edecek kalıplar (küresel `static mut` → `OnceLock`, ham okuma → güvenli okuma,
bilinen sistem çağrıları tablosu), her biri elle yapılmış sürümle karşılaştırılarak sınanır (aynı testler).

