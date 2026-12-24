# Kanıt adımlarının iş parçacığı: az olunca bellek düşer, süre uzar.
KANIT=2
sed -i -E "s/^_PROOF_THREADS = [0-9]+/_PROOF_THREADS = $KANIT/" ../rattle/bazel/proofs.bzl
