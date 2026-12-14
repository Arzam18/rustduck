# Root reductions, 14 December 2026

## What predicted a challenge?

Use the [quiet scoring sample](quiet-work-2026-12-14.md) of 64 UHO
openings. Let the champion choose two plies at 200k reported nodes
each with fresh searches. Compare the resulting identical positions
and histories after clearing the engine (cold) and after searching the
original position two plies earlier (warm). Both use Hash 16, one
thread, no book and 200k reported nodes. The trace on adb5b0c matched
de18f78 on every completed depth, score, node count, first PV move and
bestmove. Counts include the known qsearch handover convention.

On the first aspiration attempt at each depth, take completed reduced
moves only. Near means the last completed iteration's score for this
move was within 30 cp of that iteration's best. Of 18,449 near scores,
18,428 were upper bounds. A verification means that the reduced search
beat alpha and triggered a full-depth check. A raise means the move
still beat alpha after verification and any required PV search.

| Condition | Prior gap | Moves | Verified | Raised | Nodes including re-searches |
|---|---|---:|---:|---:|---:|
| Cold | ≤30 | 8,290 | 66 | 25 | 1,242,637 |
| Cold | >30 | 10,391 | 11 | 2 | 240,759 |
| Warm | ≤30 | 10,159 | 20 | 10 | 1,272,004 |
| Warm | >30 | 10,333 | 4 | 0 | 178,186 |

The rule selected 47.1% of eligible moves and covered 35 of 37 raises.
Among the near moves in ranks 5–8, 16 of 2,807 raised alpha. Among
those ranked ninth or later, 19 of 15,642 did. Restricting to ranks
5–8 would miss over half the observed near raises. Counts within a
position are correlated, and a warm search is only one prior turn.
These observations describe the current engine's successes. They
cannot tell us what a reduction missed.

Retries used 9.2% of cold nodes and 7.6% warm. Interrupted windows
used 17.5% and 23.8% respectively. These sets overlap. Warm and cold
best moves differed for 9 of 64 positions. No strength inference follows
from these differences. See [per-position data](root-signal-2026-12-14.csv).

## Which fail-lows were missed?

Build 36628ff with `--features root-trace` and run
`python3 scripts/diag/root_replay.py TRACED BOOK`. For each cold
position take the first depth-eight aspiration attempt. Replay every
completed reduced fail-low that had no verification, clearing state
and repeating the search separately for each target. Check every
earlier root event and the target rank, move and alpha against the
original. Remove only the target reduction and stop after its result.
All 64 positions reached depth eight. 58 contributed eligible moves.

| Prior gap | Replays | Reduced nodes | Full-depth nodes | Alpha raises |
|---|---:|---:|---:|---:|
| ≤30 cp | 551 | 30,265 | 45,099 | 2 |
| >30 cp | 1,209 | 20,503 | 26,080 | 0 |

Both raises came from the same position (hash prefix `370bf98e`).
At alpha 59, rank six c3e4 went from 58 to a lower bound of 108,
and rank eight e1g1 went from 38 to 61. Each had a prior gap of
four cp. At 200k the original engine eventually chose e1g1 cold
and c3e4 warm. Earlier discovery of either move is plausible, but
there is no evidence here that the final choice would improve.
The [replay details](root-replay-2026-12-14.csv) encode move, rank,
prior gap, alpha, reduced score, full score and bound for each raise.

Keep the existing test of `lmr-root-close` ahead of `lmr-root-pv`.
Do not fit another threshold or add a second CI item from this one
position. The 49% increase in nodes applies only to the 551 near
probes. Independent replays cannot estimate the cost of changing a
whole search, where move order, alpha and history would interact.
