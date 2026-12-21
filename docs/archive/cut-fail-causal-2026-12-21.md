# Causal replay of failed-cut reductions

21 December 2026

## Single-move interventions

The replay starts at the original root on the exact rejected
`cut-fail-1024` revision, `05e5bde8`, with one thread, Hash 16 and a
250,000-node cap. Duplicate unchanged replays match on search nodes,
cut events and decisions. Each intervention restores the normal
reduction at just one event. The trace checks that its path, board
keys, window, histories and node count match the original run before
the intervention. Turning off every extra reduction reproduces the
champion's root move on all three positions.

| Historical miss | Extra reductions tested | Single interventions restoring main's move | What the restoring events had in common |
| --- | ---: | ---: | --- |
| 07 | 109 | 2 | Both were checking moves at depth 4 with no TT move |
| 17 | 213 | 0 | Restoring any one reduction left the same root move |
| 21 | 171 | 1 | Depth 7, move rank 6, no TT move, corrected and refined static eval 21 points below alpha |

In miss 21, restoring the normal reduction of three plies instead of
four for White's `d5c6` under the `g2g3` line switches the root move
from `g2g3` to `a8c8`. The event occurs at node 37,077 after
`g2g3 e8d7 f1d1 f6f5 a8d5 d7e6`. This is a causal intervention in
the frozen search. It does not imply that this single event explains
the entire match loss.

## Guards

Two guards were chosen from the replay cases. One requires a TT move
at the parent. The other keeps the normal reduction for checking
quiets or when static eval is less than 50 points behind alpha.
Both restore main's choices in all three cases, including miss 17
where a single intervention was insufficient.

| Policy | Different moves vs main, 31 tactical roots at 250k | Extra reductions, 64 ordinary UHO roots at depth 14 | Geo-mean node change vs main, ordinary roots | Depth-17 bench nodes |
| --- | ---: | ---: | ---: | ---: |
| Main | 0 | 0 | 0 | 5,486,899 |
| Original failed-cut rule | 8 | 751 | −0.60% | 4,963,238 |
| Require a TT move | 0 | 31 | ≈0.00% | 5,311,477 |
| Protect checks and near-alpha static eval | 1 | 638 | −0.48% | 5,239,384 |

The 31 tactical positions include the three development cases and
serve as regression checks. The 64 UHO positions are the ordinary
cost set from the preceding calibration. Their depth-14 root moves
matched main for every arm. The position guard used 4.51% fewer nodes
in the depth-17 bench, with a smaller saving on ordinary roots and
essentially flat results in the depth-15 bench. Release tests,
perft, selftest, both eval hashes and the expected default bench
passed for the standalone branch.

## Timed screen

OpenBench test **11** is an exploratory screen of the
[position guard](https://github.com/dukky/rustduck/commit/02c0f28a)
against frozen champion `6ec623e4`. It is approved and capped at
1,536 games at 10+0.1, low priority, one thread, Hash 16, paired
UHO openings, and base scaling at 490k NPS. Both builds reported the
same 121,535-node default bench. Check the completed game count,
paired result, and fault totals before deciding whether a timed
LTC gate is warranted. CI remains the strength acceptance gate.

Local raw results are under `tmp/cut-fail-causal-2026-12-21`. The
same three positions and ordinary cost suite come from
[the kickoff's root calibration](tree-work-2026-12-21.md).
