# Rattle paket deposu

Rattle kütüphanelerinin listelendiği ve indirildiği yer: Rust'taki crates.io'nun küçük bir hali. Rattle zaten Bazel ile derlendiği için depo, Bazel'in standart "registry" biçimini kullanır; ayrı bir paket programı yoktur.

## Bir paketi kullanmak

Projenin `MODULE.bazel` dosyasına paketi ekle:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/rattle-tr/rattle/klasörünün/yolu")

bazel_dep(name = "paket_adi", version = "1.0.0")
```

`.bazelrc` dosyasına depoyu tanıt (Bazel'in kendi deposu da kalmalı, Rattle'ın araçları oradan gelir):

```
common --registry=https://raw.githubusercontent.com/cykaan/rattle-tr/main/paketler
common --registry=https://bcr.bazel.build
```

Sonra `BUILD.bazel` içinde: `deps = ["@paket_adi//:hedef"]`.

Rattle'ın kendisi şimdilik depoda değil: derleyicinin kaynaktan derlenmesi gerektiği için `local_path_override` ile yerel kopyası gösterilir.

## Paket eklemek

1. Paketin kaynağını GitHub'da bir sürüm etiketiyle yayınla (örn. `v1.0.0`). Kökünde şu olmalı:
   ```starlark
   module(name = "paket_adi", version = "1.0.0")
   bazel_dep(name = "rattle")
   ```
2. Bu klasörde çalıştır:
   ```sh
   ./paket-ekle.sh https://github.com/KULLANICI/DEPO/archive/refs/tags/v1.0.0.tar.gz DEPO-1.0.0
   ```
   İkinci değer, arşivin içindeki klasördür (GitHub'da `DEPO-SÜRÜM`). Betik arşivi indirir, parmak izini (`integrity`) hesaplar ve `modules/paket_adi/1.0.0/` altına kaydı yazar.
3. Değişikliği PR olarak gönder.

## Kurallar

- **Sürüm değişmez:** Yayınlanmış bir sürümün arşivi değiştirilmez, yeni sürüm numarası verilir. Betik aynı sürümü ikinci kez eklemeyi reddeder.
- **Kanıt durumu açık yazılır:** `proved = False`, `unproved` ya da `axioms` kullanan bir paket bunu kendi README'sinin ilk satırında belirtir.
- **Dış çağrılar bildirilir:** C ya da başka bir dilden fonksiyon çağıran (FFI) paketler, bu fonksiyonların sözleşmelerinin kanıtsız kabul edildiğini yazar.
- **Lisans:** Her pakette açık kaynak bir lisans dosyası bulunur.
- **Platform:** Rattle şimdilik yalnız x86-64 Linux'ta çalışır; paketler de bu platformda derlenebilmelidir.

## Klasör yapısı

```
paketler/
  bazel_registry.json
  paket-ekle.sh
  modules/
    paket_adi/
      metadata.json        # sürüm listesi
      1.0.0/
        MODULE.bazel       # paketin kendi MODULE.bazel kopyası
        source.json        # arşiv adresi, parmak izi, iç klasör
```
