# Rustduck process review, 20 December

## Where the time went

Matched dispatch and terminal rows by test ID in `queue-state:log.jsonl` through
`c507a4ed`. Both timestamps must be on or after 16 December UTC. This excludes
the earlier repetition test, open items, speedups, and scheduled checks. Elapsed
time includes waits between waves. It is lane time, not billed runner hours.

| Mode | Completed | Merged | Hours | Median minutes |
|---|---:|---:|---:|---:|
| LTC | 9 | 1 | 50.2 | 268 |
| STC | 8 | 3 | 16.5 | 150 |
| STC with later verification | 2 | 0 | 3.7 | 112 |
| Non-regression | 5 | 5 | 5.9 | 59 |
| Net gate | 1 | 1 | 0.3 | 18 |

The samples have different selection rules and objectives. Five non-regression
passes do not establish five strength gains. The singular path budget, correction
tune and TT PV setting all merged at their caps. Each met the configured positive
interval rule, none crossed H1. The latter two went through ordinary STC, which
does not schedule individual LTC verification. The combined UHO result is good
evidence for the group, weaker evidence for any one member.

## What to measure next

1. **Threat inputs.** Finish the running continuation. The small proxy gained
   +12.5 ±8 at fixed nodes. A 5.6% cycles/node increase costs about 5.3% of
   throughput, roughly 5 Elo using the local node-odds rule. That leaves room
   for a gain but the interval includes break-even after cost. Run the timed
   gate against the shipped engine. A win includes any benefit from extra
   training. For attribution, compare against a no-threat continuation at the
   same sample budget, initialization, schedule, data order and quantization
   stage on the next reduced-scale run. Measure the fraction of activations
   avoided by eval-cache and TT hits before optimizing threat construction.
2. **Data.** The equal-compute unique-data screen is the strongest lead after
   threats. Repeat at 1/10 with neutral 5k-node data replacing equal positions
   in the existing mix. Match total updates, phase distribution and seeds.
   Check game ranges for overlap and freeze validation before sampling.
   More distinct examples winning does not establish that any source is better.
3. **Search.** The two late all-node reductions saved 10–15% of nodes to
   depth and lost about 16 Elo each. The observed cutoff rate for a late
   move is conditional on today's reductions. It cannot count refutations
   those reductions already hide. The 17 December whole-tree miss replay
   was also unstable. Measure that missing quantity directly.

### Search experiment for the next diagnostic slot

Sample a deterministic, sparse subset of reduced quiet moves at remaining
depths 6–12. Include ordinary middlegames as well as losses. In paired
single-thread replays from the root, stop at the same **first** sampled move
and check identical position, window, histories and node count. Run its usual
reduced null-window probe in both. On a fail-low, run one extra probe at
full depth in the treatment, then terminate the replay so its TT/history
writes cannot affect later samples. Use duplicate unchanged runs to verify
determinism. Keep root positions from one game on the same side of the split.

Record reversals above alpha and incremental nodes by reduction, move rank,
TT support, prior move and whether a move evades a threat. Weight for sampling
frequency. Compare reversals recovered per million extra nodes against a
uniform one-ply relaxation at the same cost. Confirm reversals one ply deeper
on a subset. On held-out games, test whether the best simple condition still
recovers more than the uniform control. Only then try a selective one-ply
refund in actual play. A local reversal may still have no effect on the root.
This measures false negatives, complementary to the pending failed-cut test.

### Release and operating controls

- The UHO self-match confirms progress at two clocks. Balanced openings at
  120+1 change both variables. The missing balanced short-clock cell means
  the opening-versus-clock explanation remains provisional. Use the same
  pinned pair of builds on balanced short-clock games if that distinction
  will change the next search decision.
- The 1,500-game ladder has about a 7.5-point half-width. At similar variance
  600 games gives about 12. A 1,500-game release attempt therefore needs a
  point estimate around 3708 for the specified lower bound. Preselect the
  release build and sample size. Repeatedly checking the same build until it
  clears the threshold changes the meaning of the interval.
- Keep correctness fixtures independent of match outcomes. A rare forced
  mate can be demonstrably wrong even after thousands of games give an
  inconclusive estimate. Retain the LTC gate and record unresolved fixtures
  explicitly whenever a candidate fails it.
- Check the remote queue inbox or log after submission. The two missing
  requests went to a local clone. GitHub datagen is disabled, yet the
  background lane allocates a seed before dispatch and saves state after a
  failed dispatch. Count completed artifacts, never infer volume from seeds.
- The December 19 profile splits work across multiple paths. Even removing
  10% of a 4.2% refresh cost saves only 0.42% overall. Sample shares are
  machine-specific and include stalls. Prefer experiments that remove a
  memory pass or improve locality across several paths. Use fixed-node and
  hash parity, interleaved duplicates and a second CPU class before generalizing.

## Independent AVX2 screen

Against `59d2ed68`, native release, one pinned vCPU, depth 12, 24 blocks
covering each permutation of the two candidate and two baseline runs once.
Both variants passed perft and selftest 100. Every timed run searched
583,961 nodes and all builds gave evalhash `1ccf2ef0d3778df2`.
Candidate ratios use the geometric mean of the two baselines in the block.
Intervals are descriptive, based on between-block variation on one VPS.

| Change | Mean NPS difference | Median | Approximate 95% half-width |
|---|---:|---:|---:|
| Duplicate baseline | −0.78% | −0.60% | 0.91% |
| Compute material deltas directly from captures and promotions | +0.42% | −0.20% | 1.28% |
| Return early for ordinary non-king quiet moves | −0.56% | −1.28% | 1.27% |

Neither merits submission on this evidence. The separate slot layout
comparison against main gained 1.77% at the median across 18 blocks.
Next speed experiment should measure bytes written per refresh and how
often more than four rows change. The refresh loop currently writes both
the cache entry and destination on intermediate chunks, although only the
last destination is consumed. Count opportunities before changing kernels.
