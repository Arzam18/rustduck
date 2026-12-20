# Finny refresh work, 20 December 2026

The [counter build](https://github.com/dukky/rustduck/commit/1cee66c3) adds a
compile-time feature to count refresh work. Built from main at 31403db0
with native compiler flags on a VPS using AVX2. The embedded experts
continuation net and the normal benchmark positions were used.

```sh
RUSTFLAGS="-C target-cpu=native" cargo build --release --features refresh-count
printf 'bench 13\nbench 16\nquit\n' | ./target/release/rustduck
```

| Depth | Nodes | Refreshes | Chunks 2+ | Intermediate destination writes | Live row lookups | Padding lookups |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 13 | 1,057,859 | 161,977 | 32.92% | 62,859 | 1,121,372 | 668,732 |
| 16 | 3,231,589 | 485,493 | 32.34% | 179,969 | 3,329,666 | 1,970,310 |

One destination write is a 3,072-byte accumulator and one intermediate
chunk overwrites it before the final chunk completes the refresh. At
depth 16 that is about 171 bytes of logical writes per node. Those
stores may hit cache, so the byte count alone does not predict a speed
gain. Padding accounts for 37.18% of logical row lookups at depth 16.
The kernels use only the live rows. A padding lookup computes a row
address, so the count does not imply extra weight loads.

## AVX2 speed screen

Both alternatives preserve the original row order, chunk size and SIMD
kernels. The first resolves only the live row indices in each chunk.
The second resolves each row during the bitboard walk and gives the
kernel slices of those arrays directly.

The frozen control and each candidate were built on the same machine with
`RUSTFLAGS="-C target-cpu=native"`. The test alternated order for 12
depth-15 pairs per variant. Every run searched 2,233,591 nodes.
Default bench and both full eval hashes matched. The interval uses
six blocks of adjacent A/B and B/A pairs. OpenBench games were active on
other cores and there was no CPU pinning, so timing variance limits the
screen.

| Variant | Depth-15 NPS change | Approx. 95% interval |
| --- | ---: | ---: |
| [Lookup live rows per chunk](https://github.com/dukky/rustduck/commit/8fc507b3) | +0.08% | −4.89% to +5.32% |
| [Resolve addresses during the bitboard walk](https://github.com/dukky/rustduck/commit/c4eb92d7) | +0.32% | −3.95% to +4.78% |

Neither version showed a repeatable gain. Park both and the earlier
intermediate-store variant. The counters quantify how often the paths
run. They do not establish that those paths consume enough CPU time to
prioritize another kernel change.
