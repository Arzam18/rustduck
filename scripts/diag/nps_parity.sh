#!/bin/bash
# NPS parity check across machines (18 Dec): rustduck main vs Clover 9.1 on the
# same 50 positions, single thread, plus a cycles profile of rustduck when
# `perf` is available. Run from a rustduck checkout on the machine to measure:
#
#   scripts/diag/nps_parity.sh <clover-binary> [out-dir]
#
# Set RUSTDUCK_NO_AVX512=1 to measure the AVX2 kernels on an AVX-512 machine.
set -u
CLOVER=$1; OUT=${2:-tmp/nps-parity}; mkdir -p "$OUT"
# Symbols kept (line tables only) so the profile names functions; no effect on speed.
CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=line-tables-only \
  RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build --release -q || exit 1
cp target/release/rustduck "$OUT/rustduck"
git log --oneline -1 > "$OUT/commit.txt"
grep -m1 "model name" /proc/cpuinfo > "$OUT/cpu.txt"
grep -o -m1 -w "avx512f\|avx512vbmi2\|avx512vnni" /proc/cpuinfo | sort -u >> "$OUT/cpu.txt"
for i in 1 2 3 4 5; do printf "bench 13\nquit\n" | "$OUT/rustduck" | grep -E "Nodes/second|NNUE SIMD"; done > "$OUT/bench13.txt"
python3 scripts/peer_nps.py --engine rustduck="$OUT/rustduck" --engine clover="$CLOVER" \
  --option Hash=16 --depth 12 --movetime 1000 --repeats 2 > "$OUT/peer_nps.txt" 2>&1
if command -v perf >/dev/null; then
  printf "bench 14\nquit\n" | perf record -q -e cycles:u -F 2000 -o "$OUT/perf.data" "$OUT/rustduck" > /dev/null 2>&1
  perf report -i "$OUT/perf.data" --no-children --sort symbol --stdio 2>/dev/null | grep -E "^ +[0-9.]+%" | head -30 > "$OUT/profile.txt"
fi
tail -3 "$OUT/peer_nps.txt"; cat "$OUT/bench13.txt" | sort | uniq -c | head
