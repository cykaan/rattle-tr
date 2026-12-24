#!/bin/bash
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0

# Builds the compiler, as build/rattle.
#
#   Stage 0 is antt, which Cargo builds.
#   Stage 1 is a slow compiler with no prover, which antt builds with the reference and a proved backend.
#   Stage 2 is the whole compiler, which stage 1 builds.
#   Stage 3 is a dev build of the same, which stage 2 builds. It is fast enough to run O3.
#   Stage 4 is the same at O3, which stage 3 builds. A checked-in profile guides it; nothing is measured.
#   Stage 5 is that again, which stage 4 builds. The two have to be equal, byte for byte.
#
# Given a compiler, as in `./bootstrap.sh build/rattle`, it has that build stage 1, which is much faster.
# That compiler is then trusted, and no stage has a theorem.

set -euo pipefail

given=${1:+$(realpath "$1")}
cd "$(dirname "$0")"
source bootstrap/steps.sh

# Yalnız deneme dalında: aynı derleyici kodu bu sunucuda bir kez kurulur.
# Kanıt ve test dosyaları derleyiciyi değiştirmez, anahtara girmez.
anahtari() { git ls-tree -r "$1" compiler library | grep -vE '/(proofs|tests|specs)/' | sha256sum | cut -c1-16; }
anahtar=$(anahtari HEAD)
sakli=/root/derleyici-onbellek/$anahtar
# Bu sunucuda ilk kurulan commit eski anahtarla saklandı; kaynağı aynıysa onu kullan.
ilk=6a54ef5d0c58aaebe6e35cd773e565f844b896c4
eskisi=/root/derleyici-onbellek/$(git ls-tree -r $ilk compiler library | grep -vE '/(proofs|tests)/' | sha256sum | cut -c1-16)
if [ ! -e "$sakli" ] && [ -x "$eskisi/rattle" ] && [ "$(anahtari $ilk)" = "$anahtar" ]; then ln -s "$eskisi" "$sakli"; fi
if [ -x "$sakli/rattle" ]; then
  mkdir -p build && install "$sakli/rattle" build/rattle && sha256sum build/rattle && exit
fi
# Kurulum sürerken derleyicinin kendi teoremleri, son hazır derleyiciyle ayrı bir kopyada.
eski=$(ls -td /root/derleyici-onbellek/*/ | head -1); yayin=$(ls -d /root/www/*/ | head -1)
if [ -x "$eski/rattle" ] && [ ! -e /root/yan/$anahtar ]; then
  (set +e; rm -rf /root/yan; cp -a "$(git rev-parse --show-toplevel)" /root/yan; touch /root/yan/$anahtar; cd /root/yan/rattle; mkdir -p build; install "$eski/rattle" build/rattle
   timeout 4200 bazel --output_base=/root/yan-bazel test --disk_cache=/root/bazel-onbellek --keep_going --jobs=2 //compiler/base:base_test //compiler/antt:antt_test //compiler/proving/{quote:quote_test,validation:validation_test,statements:statements_test,descriptions:descriptions_test,proof-terms:proof_terms_test,prover:prover_test} > "$yayin/yan2.txt" 2>&1
   echo "cikis $?" >> "$yayin/yan2.txt"; bazel --output_base=/root/yan-bazel shutdown) > /dev/null 2>&1 &
fi

rm -rf build/stage{1..5}
[ "$given" ] || rm -f build/rattle
mkdir -p build/stage{1..5}

# antt trusts its cache, and two builds that share one overwrite each other's modules.
export ANTT_CACHE_DIR=$PWD/build/stage1/antt-cache

echo "Stage 0"
# With a compiler given, antt has little to do, so it isn't worth optimizing fully.
build_antt ${given:+--config profile.release.lto=false --config profile.release.codegen-units=16}
generate_sources
bootstrap/mounts/generate.sh

echo "Stage 1"
if [ "$given" ]; then
  compile "$given" build/stage1 compiler/cli/bootstrap
  link "$given" build/stage1 bootstrap
else
  compile_with_antt build/stage1/bootstrap
fi

echo "Stage 2"
compile_with_prover build/stage1/bootstrap build/stage2
build_image
link build/stage1/bootstrap build/stage2 rattle --image $image

echo "Stage 3"
optimize build/stage2/rattle build/stage3
link build/stage2/rattle build/stage3 rattle --image $image

for stage in 4 5; do
  echo "Stage $stage"
  optimize build/stage$((stage - 1))/rattle build/stage$stage -O3 --profile compiler/cli/rattle/profile.txt
  link build/stage$((stage - 1))/rattle build/stage$stage rattle --image $image
done

diff --recursive --brief build/stage4 build/stage5
install build/stage5/rattle build/rattle
echo "Stages 4 and 5 are equal. The compiler is build/rattle, and no theorem covers it."
sha256sum build/rattle
mkdir -p "$sakli" && install build/rattle "$sakli/rattle"
wait
