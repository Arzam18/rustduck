# Quiet move scoring, 14 December

On `research/quiet-work` (92715bc, feature `quiet-work`), compare with
de18f78 using one thread, cleared Hash 16 and 200k reported nodes per
position. All 943 completed-depth and bestmove records matched on the
fields checked (score, nodes and move). This run measured events only.

Use the 64 distinct positions with the lowest SHA256 of `quiet14 ` plus
the first four FEN fields, adding ` 0 1` to search. The book was
UHO_Lichess_4852_v1.epd, SHA256
`7a7f6470615a69c6cf23d565417701d38732876f480af90d67b42abade35644a`.
See [per-position counts](quiet-work-2026-12-14.csv).

In negamax excluding root, ProbCut and qsearch, 1,646,336 pickers scored
at least one quiet other than the TT move. Only 917,208 reached the
quiet stages. Of 51,736,108 scores, 22,505,550 (43.5%) belonged to
nodes that never got there. The picker yielded 13,387,134 quiets and
cleared 5,894,351 at the fixed move-count limit.

Recomputing scores with current history on reaching quiets, preserving
the original killers, counter and TT move, changed the first choice 635
times (0.069% of reached nodes) and the first choice or remaining buffers
21,326 times (2.33%). The search always used the original scores.

Simple deferral would need a strength test. Even the entire picker
constructor accounted for only about 3.5% of default-path samples in
the [profile](speed-2026-12-14.md). Reopen for speed only with a cheap
way to preserve the original history and tie order.

## Search candidate screen

On 14 December, `search-defer-quiets` (5a648b6) also delayed threat
maps until needed. Against de18f78 the default bench changed from
186,266 to 177,494 nodes, depth 15 from 3,717,062 to 4,209,808.
Both evaluation signatures matched. All 80 active local tests passed.

Use the same 64 positions and settings above, alternating which engine
goes first per position, one warmup each. Both x86-64-v3 builds shared
one reserved physical core in turn while games continued on other cores.
Elapsed time from go to bestmove totalled 9.299 s for base and 9.538 s
for candidate. Geometric mean paired throughput change was −2.50%
(approximate 95% interval −4.04% to −0.93% using log ratios). Best
moves differed on 15 positions. Search trees differ, so this screens
overall throughput under fixed node budgets. It cannot isolate instruction
cost or establish strength. No CI game request.

## Three-way check, 14 December

The deferred implementation buffers quiet moves separately, scans that
buffer to assign scores later, and checks whether the quiet stage has
been reached in the move loop. To estimate the cost of that structure,
build a third variant (split) from 5a648b6. In negamax replace
`let mut maps = None;` immediately after the empty-picker test with

```rust
let m = node_threat_maps(board, &params);
picker.score_quiets(board, engine, &m, counter_move, prev_move, &killers);
let mut maps = Some(m);
```

This restores the original history read timing. Both standard benches
match de18f78 for split. Both evaluation hashes and counts match across
all three builds. Run the same 64 positions as above twice, cycling
through the six permutations of base, defer and split in that order and
reversing each triple on pass two. Warm up each binary on the last
position first. Clear the engine between positions and wait for readyok
before timing go to bestmove. All engines run one at a time with one
thread. Average the two log throughput ratios within each position, then
report the geometric mean and approximate 95% interval across 64 positions.
This accounts for repeated positions within each machine. The intervals
do not capture differences between builds or shared machine load.

| Throughput change | [M3 NEON](quiet-timing-2026-12-14.csv) | [x86-64-v3, AVX-512 runtime](quiet-timing-x86-2026-12-14.csv) |
|---|---:|---:|
| Split vs base | −0.93% [−1.34, −0.53] | −3.16% [−4.30, −2.01] |
| Deferred vs split | +1.48% [+0.74, +2.23] | +1.72% [+0.54, +2.92] |
| Deferred vs base | +0.53% [−0.09, +1.15] | −1.50% [−2.76, −0.22] |

Deferred vs base by pass was +0.46% and +0.60% on M3, −2.41% and
−0.58% on x86. The x86 core was reserved from the match workers,
with concurrent matches on other cores. On both machines the split
control matched all 879 completed depth lines per pass and every
best move. Deferral changed the same 15 of 64 best moves on both.

The split implementation costs more on x86 than the measured benefit
of delaying its work. The latter includes changes in search order.
The control cannot separate memory traffic, branching and compiler
effects. Reconsider only if the extra list and per-move checks can
be removed. No strength test requested.
