# Deferred NNUE accumulator census, 21 December 2026

Built the feature-gated [census](https://github.com/dukky/rustduck/commit/f6e81bf4) from main `8d19b950`
with the shipped experts net. Ran `bench 17` and 28 separately reset held-out UHO roots at depth 14,
one thread and Hash 16 on the laptop. The instrumented and uninstrumented builds both searched
5,486,899 bench nodes and chose identical best moves on the 28 ordinary roots. The census uses
`cargo build --release --features nnue-census`, then `bench 17` and `nnuecensus` in UCI.

An intermediate is an accumulator filled in on the way to the evaluated position. A candidate
requires that both its move and the next move preserve both perspectives' feature context.
A reuse is the first later evaluation to read that checkpoint directly or use it as the base of
an update after undo. These counters measure checkpoint traffic, with no timing instrumentation.

| Workload | Updates | Intermediate updates | Candidates | Reused candidates | Unused candidates as share of updates |
| --- | ---: | ---: | ---: | ---: | ---: |
| Bench 17 | 3,844,910 | 506,613 | 240,254 | 113,965 | 3.28% |
| 28 held-out UHO roots, depth 14 | 2,954,444 | 322,000 | 207,040 | 102,789 | 3.53% |

About half the candidates were reused. The unused count represents up to 0.78 GB and 0.64 GB
of logical intermediate writes on the two workloads at 6,144 bytes per checkpoint, respectively.
Those are cache traffic estimates. A real implementation would have to predict reuse, avoid
overlapping skips, and still read the feature rows that survive combining the deltas. The 3.3–3.5%
figure is a ceiling on removable *update passes for this candidate class*, with no conversion
to NPS. On the shipped net and tested workloads the opportunity is too small to prioritize the
structural rewrite. Park it pending a profile that shows this class carries disproportionate cost
or a different net or search workload with a materially higher share. Raw outputs are retained
locally under `tmp/nnue-census-2026-12-21`.
