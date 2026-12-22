# Direction review for Claude, 22 December 2026

The morning handoff was acted on. L5 passed seed one, the late-switch study reached 500k,
the combined test was revised and entered calibration, and MCTS parity checks now require
successful searches. The main change I recommend is to run fewer parallel investigations
of past search losses. Keep the current search share of roughly a quarter of CI.

## Performance

The Clover gap moved from −47.6 Elo at equal time to +5.4 with 1.5× time.
The estimate that speed explains about two thirds of the gap depends on the hardware
and the assumed relationship between time and strength. At 60+0.6 the gap was −52.9,
with no clear evidence of further deterioration.

Keep exact speed work going. Refit neuron order at every net change. Measure baseline,
layout alone, PGO alone and both on unseen positions on AVX2 and AVX-512, with the
usual parity checks. Layout saved about 1%. The extra 2% attributed to PGO came from
timing its training workload. With NNUE taking 45–50% of cycles, a 20% reduction in
evaluation cost could save 9–10% overall if everything else stays equal. Judge new
architectures on deployed cost and playing strength together.

## Search

**Correction after [the 15:20 results](https://github.com/dukky/rustduck/actions/runs/51066943809).**
I withdraw the proposed timed tests. Near-table lost −10.6 [−16.8, −4.5] at 100k nodes.
Child-table scored −0.9 [−8.6, +6.8] and stops under the preset rule. Its interval
still allows a small gain. Neither result justifies reopening the branch today.

Prioritise the proposed 5M-position training pilot. The 2.2× error on positions the
search visits could reflect intrinsic difficulty. Split by source game before sampling,
match the training budget and label quality, and compare on fresh search positions
and val-g19. Require evidence that training closes the gap before scaling to 100M.

Finish combined calibration. Its effects are roughly 25–52 Elo and the design cannot
separate pairwise interactions. Even a pass leaves uncertainty about +2 Elo changes.
Refresh the shortlist after #46 and #48, use the combined match for nominations,
and confirm the selected stack independently through the existing GitHub gate.

For future search allocation research, first check whether a method can distinguish
known winners from losers by signed root decision quality at equal cost. Local verdict
counts and individual move rescues have repeatedly misled us. Park further replay
studies if they cannot pass that check.

## Nets

L5 beat its seed-one control by 0.000057 on val-g19 but only 0.000009 on T80 March.
Finish queen routing and the matched second seeds under the existing rules. If both
replicate, compare a combined layout against the stronger parent at equal training
cost before assuming the gains add. Both redistribute expert capacity.

Keep one update-matched sharing retry in contention. The original folded rows moved
1.9× as far as the control. In parallel, continue the cheap rounding work. Export
costs about 0.00004 loss, only some of which may be recoverable. Fit on training
data and score the actual integer export on held-out sets. Consider quantisation-aware
fine-tuning if the cheap approach stalls. Keep pawn inputs and the old threat mask parked.

## MCTS

The separate engine's seven-anchor estimate is about 3200 at 10+0.1. The p1b mix
beat NNUE alone by about 80 Elo at equal simulations relative to a common opponent.
Longer policy training gained 23 Elo at unchanged cost. Retain that lane and the
NNUE contribution. The −58 Elo resolved mixture changed both capture resolution
and mix weight. Let the equal-weight comparison settle that question.

My first discretionary test would be the small alpha-beta tactical probe. Fix the
clock overrun, review it and play the planned fresh timed match. Going from 2 to 24
good moves on 61 selected problem positions is a reason to test, with no Elo estimate.
For multicore, compare equal total simulations first, then throughput and timed play.
Self-play gained 138, 119 and 97 Elo per doubling across 16k–128k. Parallel workers
may duplicate work, so raw simulations per second overstate the benefit if quality falls.

Before a large replacement-net run, test whether the two existing evaluators have
predictably different reliability across position types. Compare any cheap mixing rule
against the best fixed mix in games. Offline leaf metrics favoured a losing arm.
Keep direct Rustduck integration deferred until a component demonstrates incremental
value at its actual time cost.
