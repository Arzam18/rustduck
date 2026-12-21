# Search screens and capture-only staging, 21 December 2026

## Quiet-check SEE margin

[Candidate](https://github.com/dukky/rustduck/commit/178f0ef7), main control
`ca67879b`. An earlier experiment exempted quiet checks completely from
static exchange evaluation (SEE) pruning. This version extends the
existing allowance by two pawns when a quiet rejected by SEE gives
check, then tests the wider threshold. Other quiets use the original
threshold.

The candidate searched 124,414 nodes at default bench depth and
2,723,066 at depth 15, versus 121,535 and 2,233,591 for main. Both eval
hashes matched.

The laptop screen played 96 colour-reversed opening pairs with
Fastchess, one thread, 16 MiB hash, book off, 16,000 nodes per move
and three concurrent games. Openings were sampled from
`UHO_Lichess_4852_v1.epd` by reservoir sampling with Python
`random.Random(122121)`. Draw adjudication was 45 moves, eight
consecutive moves, 12 cp. Two-sided resign was five moves at 800 cp,
with a 160-move cap.

| Games | Wins | Draws | Losses | Pentanomial 0–2 | Elo estimate and 95% interval |
| ---: | ---: | ---: | ---: | --- | --- |
| 192 | 54 | 81 | 57 | 3, 31, 33, 24, 5 | −5.43 ±33.17 |

The interval includes sizeable gains and losses. The screen found no
positive signal to justify a timed gate given the 21.9% increase in
depth-15 nodes. Parked. Raw games and the sampled opening list are in
the local scratch directory for this screen. The opening subset SHA-256 is
`e6e0c7cff3fc39b063319a73441d1e817627d7519725e36aa0458e111abef020`.

## Capture-only move staging

The capture-only move generator returns captures and quiet queen
promotions. The candidate specializes staging for that move set,
retaining the same TT move policy, SEE threshold and capture scores
while avoiding reclassification and writes to a losing-capture buffer.
The normal picker follows the existing path.

[Candidate branch](https://github.com/dukky/rustduck/commit/f43beba6).
On the M3 laptop, the three warmed processes comprised main, a duplicate
of main and the candidate. All six orders ran at each depth. Every
comparison matched node counts, and the default bench and both eval
hashes matched as well. Intervals are paired log-ratio t intervals.

| Bench depth | Nodes | Duplicate main NPS change | Capture-only NPS change |
| ---: | ---: | ---: | ---: |
| 15 | 2,233,591 | +0.43% [−0.63%, +1.49%] | −0.31% [−1.38%, +0.77%] |
| 16 | 3,231,589 | +0.03% [−1.26%, +1.35%] | +0.64% [−0.16%, +1.43%] |

No gain cleared the noise control or the 2% confirmation bar. Parked.

## LMR after a strongly refuted null move

[Candidate](https://github.com/dukky/rustduck/commit/f2294ed6). A null
search failing at least one pawn below beta can expose a threat the real
move must address. At expected cut nodes from depth 6, the candidate
takes one ply off the cut-node reduction premium for ordinary quiets in
the early LMR range (moves 4–8 at defaults). The pending
`cut-fail-1024` takes its signal from the results of already-searched
legal moves. This version uses the null search result.

The default bench is 120,545 nodes. At depth 15 the candidate searched
2,377,384 nodes against main's 2,233,591 (+6.44%). Both eval hashes match.
The laptop uses the same paired openings and match settings as the
quiet-check screen, with 24,000 nodes per move.

| Games | Wins | Draws | Losses | Pentanomial 0–2 | Elo estimate and 95% interval |
| ---: | ---: | ---: | ---: | --- | --- |
| 192 | 49 | 94 | 49 | 3, 24, 43, 22, 4 | 0.00 ±30.59 |

The fixed-node result is flat with a wide interval. Parked given the
larger depth-15 tree and no supporting gain in the screen.
