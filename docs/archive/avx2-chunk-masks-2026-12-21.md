# Exact AVX2 chunk-mask screen, 21 December 2026

Profiled the shipped search and experts net at `8d19b950`, which is engine-identical to the
session's starting main. The desktop is a Zen 5. All runs used one pinned logical CPU and
`RUSTFLAGS="-C target-cpu=native"`. The depth-15 profile retained line tables and sampled user
cycles. Native NNUE used AVX-512. The forced 256-bit profile permitted AVX-VNNI and attributed
9.8% of samples to the sparse L1 and its output layers. AVX2 activation and fused update sampled
the zero-mask and list-building instructions heavily. This motivated passing nonzero masks
directly from the 256-bit activation kernels to L1.

Both prototypes preserve the integer dot products and scan in ascending chunk order. The first
chooses the index format inside the producer loop. The second specializes that loop at entry.
For the forced-AVX2 timings we disabled both AVX-512 NNUE and VNNI. The desktop build itself
still uses the native CPU target. Native timings leave AVX-512 enabled, so the first prototype
takes the original indexed kernel path in that comparison.

| Mode and prototype | NPS change (95% interval) | Duplicate-main NPS change (95% interval) | Retired instructions |
| --- | ---: | ---: | ---: |
| AVX2, mask | +1.01% (−1.97% to +4.08%) | +0.90% (−1.34% to +3.18%) | +3.36% |
| AVX2, specialized mask | −0.87% (−5.22% to +3.68%) | +1.01% (−1.02% to +3.09%) | +0.76% |
| Native, first prototype | +2.38% (−0.31% to +5.15%) | +2.00% (−1.50% to +5.62%) | +0.29% |

Each row uses six randomized blocks with both baseline orders represented for every candidate
position. Each candidate is compared with the geometric mean of the two main timings within its
block. Intervals are t intervals on the paired log ratios. Other desktop jobs continued on other
cores, so wall-clock and hardware-cycle noise were visible in the duplicate control. Every timed
run searched 3,231,589 nodes. Both forced-AVX2 prototypes also matched at depth 15 (2,233,591),
and both evaluation hashes matched. The refined variant matched the default bench (121,535).

The loop specialization recovered most of the added instructions, with no corresponding NPS
gain. Park the mask format. No engine changes or merge-queue submission.

A second profile used 12 ordinary UHO roots from the held-out set, fresh games, depth 16 and
16 MiB hash. Both CPU modes searched 4,329,029 nodes. On native, the fused update kernels took
16.4% of cycle samples, the sparse L1 and output layers 9.0%, and `MovePicker::next` 8.7%. With
AVX2 and VNNI disabled as in the timed test, the fused update's main closure took 23.0%, the
sparse L1 and output layers 10.6%, and `MovePicker::next` 7.1%. Finny refresh accounted for
6.4% native and 6.1% forced AVX2, below the 8.5–9.5% seen on the depth-15 bench profile.
The native picker profile attributes about 0.8% of total samples directly to the continuation
history read in quiet scoring and 0.8% directly to scanning for the best scored move. Several
iterator or unattributed samples cannot confidently be assigned to either. A follow-up should
separate those paths more precisely before another exact move-ordering implementation.

Raw profiles, timing blocks and scratch patches are retained locally in
`tmp/avx2-mask-2026-12-21`.
