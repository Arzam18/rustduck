# Aspiration retries and exact search speed, 21 December 2026

## Aspiration widening

[Bound-step prototype](https://github.com/dukky/rustduck/commit/c5441025).
A failed aspiration search supplies a fail-soft score beyond the current
window edge. The prototype moves that edge by at least the current
widening step and at most twice that step, aiming for a normal window's
worth of headroom beyond the returned score. The opposite edge is
unchanged.

On an AVX2 VPS, a single diagnostic binary toggled that rule and recorded
nodes for each failed root search. All runs used the default fixed-depth
bench positions, one thread and fresh state per position.

| Bench depth | Main retries | Prototype retries | Main nodes in failed attempts | Prototype nodes in failed attempts | Total nodes, main / prototype |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 9 | 42 | 45 | 26,275 | 27,267 | 121,535 / 122,527 |
| 15 | 90 | 94 | 672,756 | 670,452 | 2,233,591 / 2,227,579 |
| 17 | 105 | 112 | 1,589,952 | 1,603,968 | 5,486,899 / 5,496,039 |

The bounded jump added retries at every depth. Failed-attempt work fell
slightly at depth 15 and rose at 9 and 17. Park the prototype on this
evidence. No match submitted.

## Exact speed candidates

The control is main at `fd8320d9`. The two candidates each apply one
change to the same engine source.

- [Late-move scoring](https://github.com/dukky/rustduck/commit/26cddb63)
  skips scoring quiets already excluded by the fixed late-move limit when
  entering the quiet stage.
- [SEE no-recapture](https://github.com/dukky/rustduck/commit/9b5cdf9f)
  returns the immediate exchange gain when post-move occupancy leaves no
  opponent attacker. The reference-SEE and threshold differential tests
  passed.

All three builds share the embedded net and x86-64-v3 compile flags.
Paired runs use one pinned desktop core, AVX2 NNUE forced, and all six
orders of the three builds at each depth. The GPU training job remained
active. The script checks the default bench and both eval hashes first,
and asserts equal node counts in every timed block.

| Bench depth | Nodes | Late-move scoring NPS change | SEE no-recapture NPS change |
| ---: | ---: | ---: | ---: |
| 15 | 2,233,591 | −0.20% [−4.09%, +3.86%] | −1.10% [−4.37%, +2.28%] |
| 16 | 3,231,589 | −1.93% [−3.93%, +0.12%] | −4.52% [−8.65%, −0.19%] |

Intervals are t intervals on six paired log NPS ratios per depth.
Default bench nodes were 121,535. Both eval hashes and evaluation counts
matched. Park both candidates.

A second pass measured user-space hardware counters in three rotated
runs at depth 16. Medians subtract each binary's separate startup-only
run before dividing by the matched node count.

| Variant | Retired instructions per node | Cycles per node |
| --- | ---: | ---: |
| Main | 7,205 | 2,578 |
| Late-move scoring | 7,238 (+0.46%) | 2,642 (+2.50%) |
| SEE no-recapture | 7,211 (+0.08%) | 2,569 (−0.34%) |

The late-move scoring change adds instructions despite avoiding some
history reads. The extra SEE check leaves retired work nearly flat, and
the second pass does not reproduce the large NPS loss.
