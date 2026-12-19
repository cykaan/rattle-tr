#!/bin/sh
# rr_nav'ı Rattle'da adım adım dener. Gerekenler: rattle/build/rattle (derleyici, bootstrap.sh ya da
# indirilen ikili), bazel (Bazelisk), gcc. Kaynak: RUSTREAL (varsayılan ../../rustreal-rattle).
# Her adımın çıktısı rustreal/sonuc/<adım>.txt'ye yazılır; ilk hatada durur.
set -u
cd "$(dirname "$0")/.."
kaynak="${RUSTREAL:-../../rustreal-rattle}"
[ -x build/rattle ] || { echo "build/rattle yok: önce derleyiciyi derleyin ya da indirin"; exit 1; }
mkdir -p rustreal/rr_nav/src && cp "$kaynak/nav/src/lib.rs" rustreal/rr_nav/src/lib.rs
mkdir -p rustreal/sonuc
adim() {
  ad="$1"; shift
  echo "== $ad: $*"
  start=$(date +%s)
  if "$@" > "rustreal/sonuc/$ad.txt" 2>&1; then
    echo "   tamam ($(( $(date +%s) - start )) sn)"
  else
    echo "   HATA ($(( $(date +%s) - start )) sn), son satırlar:"; tail -25 "rustreal/sonuc/$ad.txt"; exit 1
  fi
}
adim 1-kanitsiz-derleme bazel build //rustreal/rr_nav:rr_nav_kanitsiz
adim 2-kanitsiz-testler bazel test //rustreal/rr_nav:rr_nav_kanitsiz_test --test_output=errors
adim 3-guvenlik-kaniti bazel build //rustreal/rr_nav:rr_nav
adim 4-kanitli-testler bazel test //rustreal/rr_nav:rr_nav_test --test_output=errors
echo "Hepsi geçti: rr_nav Rattle'da derlendi, testleri geçti ve güvenli olduğu kanıtlandı."
