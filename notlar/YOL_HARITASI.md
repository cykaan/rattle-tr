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

Bugün `kutuphaneler/regex` aslında regex-lite (aynı arayüz; `regex::bytes`, `RegexSet`, `\p{..}` yok, yalnız PikeVM).
Asıl regex dört parçalı: regex-syntax → regex-automata (+ aho-corasick, memchr) → regex.

- regex-syntax: Rattle'da derleniyor ve testi geçiyor (std'ye `char: TryFrom<u8>` eklendi). Kanıtı denenmedi.
- memchr: kayıtta, kanıtlı (SIMD yolları güvenli dilim koduyla).
- regex-automata: tarama 5 engel — dilime `Index`/`IndexMut` (port bunu kapatıp kendi kullanımlarını gömüyor),
  birkaç `unsafe` yol. Sıra: port → Rattle'da derleme → kalan engellere Rattle sürümü.
- aho-corasick: 6 engel — dilime `Index`/`IndexMut`, `#[repr(packed)]`; 200'ü aşkın `unsafe`. Derlenmesi gerçekçi,
  kanıtı uzun iş.
- Sonra regex 1.x'in kendisi (ince cephe). Hedef: önce **derlenen** asıl regex `regex` adıyla; regex-lite
  `regex-lite` adıyla kayıtta kalır, kanıtlı regex isteyen onu kullanır.

## serde'nin eksik impl'leri

serde_core'da `rattle` özelliğinde kapalı olanlar ve yolu:

| Eksik | Neden | Yol |
|---|---|---|
| `Serialize/Deserialize` for `Path`, `OsStr`, `CStr` | Rattle'da boyutsuz yapıya impl yok; bunlar `RefPath<'a>`, `RefOsStr`.. biçiminde | Rattle biçimlerine yaz: `impl Serialize for RefPath<'_>` vb. (trait serde'nin, orphan kuralına uyar) |
| `&Path` | aynı | `RefPath` impl'i karşılar; `&Path` kullanan türetmeler için port'ta eşleme |
| `Box<CStr>`, `Box<OsStr>` | Rattle'da böyle türler yok | Rattle karşılıkları (`CString`/`OsString` ya da `Arc`/`Rc` biçimleri) için impl; yoksa kapalı kalır |
| `Cow<T>` | `ToOwned::Owned` sınırı bir `Drop` impl'i istiyor; Rattle'ın `Cow<R, O>`'su farklı biçimde | `CowStr`, `CowSlice`, `CowPath` için ayrı impl'ler |
| `Display for dyn Expected` | `dyn`'e impl | `&dyn Expected` için var; çağıranlar etkilenmiyor, kalabilir |

Her biri Rust'ta değişmeden kalacak (yalnız `rattle` özelliğinde), serde_json ile Rust çıktısıyla karşılaştırılacak.

## rust2rattle'ın otomatik kuralları (bugün eklendi)

Denetimsiz UTF-8 → denetimli; ASCII dışı adlı test kodu ayıklanır; yazılmış `clone_from` kapanır; yalnız
`debug_assert!` için ham işaretçi kapanır; makroyla `str/Path/OsStr/CStr` trait argümanı kapanır.
Sıradaki aday kalıplar: `static mut` (log) → `OnceLock`/atomik; köprüde elle yazılacak öğeler (base64 7, once_cell 2,
hashbrown 10).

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
