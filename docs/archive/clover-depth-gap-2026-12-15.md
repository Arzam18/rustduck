# Search work by depth against Clover 9.1

The comparison uses Rustduck `2f8c4a5` and the existing Clover 9.1 binary
(SHA-256 `b3287e547c15684a51ae2de8e85f5925c1dcf329b5392c848404e053b9f5d280`).
Clover is a black-box UCI reference. Rustduck was built in release mode
for x86-64-v3. Both used one thread, 64 MiB hash, no book or tablebases,
and `ucinewgame` before each position. The desktop ran one engine at a
time on a pinned logical CPU, alternating which engine went first.

## Reproduction

The [research branch at 9ce97f5](https://github.com/dukky/rustduck/tree/9ce97f5)
contains `scripts/diag/clover_depth_gap.py` and the Rustduck counters.
The comparison ran each engine at 1.2 million reported nodes on 48 UHO
openings, 48 positions from the earlier node-map middlegames, and all
31 Clover misses. The runner deduplicates the first four FEN fields and
sorts by SHA-256 of `clover-gap14 ` followed by the cohort and those
fields. Its input middlegames are
`scripts/diag/nodemap-fens.txt` from [5995ea3](https://github.com/dukky/rustduck/tree/5995ea3).
The UHO input SHA-256 is
`7a7f6470615a69c6cf23d565417701d38732876f480af90d67b42abade35644a`.
The middlegames file SHA-256 is
`65986287c942423986122c242a164a1541fb2ee0a1ac9517938df21431112f35`.
The miss file is the repository's `scripts/diag/clover-misses.epd`.

Replay with the same runner using regular Rustduck for `--base`,
instrumented Rustduck for `--other`, `--count 12`, and
`--limit 'nodes 200000'`. This measures 12 openings, 12 middlegames and
31 misses. No search choices depend on any of the counters. A negamax
entry that hands the same position to quiescence is counted twice by
Rustduck's UCI nodes. The trace counts this event so it can be removed
from the Rustduck numerator in paired depth comparisons. Clover's
reported counts are used as given.

The original runs completed on 14 December. The desktop restarted before
the logs could be read from RAM, so the run was repeated on 15 December
with the data written to disk.

## Matched depth and node budgets

Each number below is the geometric mean of the paired Rustduck/Clover
node ratios. Only include positions with an exact, completed iteration
reported by both engines at that depth.

| Labelled depth | Matched positions | All | Openings | Middlegames | Clover misses |
|---:|---:|---:|---:|---:|---:|
| 4 | 127 | 5.17× | 4.93× | 5.38× | 5.22× |
| 8 | 127 | 2.29× | 2.31× | 2.18× | 2.43× |
| 10 | 127 | 1.99× | 1.92× | 1.96× | 2.17× |
| 12 | 127 | 2.00× | 2.09× | 2.00× | 1.90× |
| 14 | 127 | 2.21× | 2.24× | 2.34× | 1.97× |
| 16 | 124 | 2.43× | 2.64× | 2.34× | 2.24× |

The gap is large early and widens again from depth 12 to 16. On the 124
positions that reached both depths, the per-ply growth factor over this
interval was 1.514 for Rustduck and 1.437 for Clover. Between depth 8 and
12, over all 127 positions, it was 1.686 and 1.742 respectively. This
updates the earlier finding of a roughly constant gap past depth 8.
The depth-16 opening cohort had all 48 positions, so the widening there
does not come from dropping the slowest positions.

| Reported node budget | Mean completed depth, Rustduck | Mean completed depth, Clover |
|---:|---:|---:|
| 50,000 | 10.40 | 12.18 |
| 200,000 | 13.63 | 16.08 |
| 1,000,000 | 18.09 | 21.48 |

The engines chose the same final move on 91/127 at the 1.2M cap. This
measures agreement. It does not establish which other moves were better.
Engine-specific depth labels and node accounting limit comparisons of
selectivity. The paired data cannot isolate evaluation quality or map
nodes directly to Elo.

## Rustduck trace

All 55 best moves and 752 completed iterations matched the plain binary
on move, score and nodes. The 752 iterations also matched their prefixes
from the 1.2M run. The trace counted 11,000,023 nodes. Fifteen searches
overshot the requested limit by one to four nodes. Of all counted visits,
33.24% were quiescence entries and 19.41% were same-position handoffs
already counted by negamax. Removing those handoffs gives the following
sensitivity check against Clover's reported nodes.

| Labelled depth | Matched positions | Reported ratio | With Rustduck handoffs removed |
|---:|---:|---:|---:|
| 4 | 55 | 4.89× | 3.49× |
| 8 | 55 | 2.44× | 1.86× |
| 10 | 55 | 2.14× | 1.67× |
| 12 | 54 | 2.03× | 1.61× |

Late quiets are quiet moves searched outside check after four or more
moves have already been searched at that node. Depth below is remaining
depth in the move loop. Alpha raises include beta cutoffs. Retry columns
count calls, so one move can contribute to both columns.

| Remaining depth | Late quiets searched | Raised alpha | Cut off | LMR retries | PVS retries |
|---:|---:|---:|---:|---:|---:|
| 1 | 409,595 | 11,049 | 8,146 | 0 | 2,985 |
| 2 | 515,821 | 9,811 | 8,478 | 0 | 2,050 |
| 3 | 587,914 | 6,598 | 5,929 | 5,733 | 1,064 |
| 4+ | 1,645,992 | 5,687 | 4,789 | 8,170 | 2,043 |

At depths 1–3, 1.81% raised alpha and 1.49% cut off. There were 0.78
retry calls per 100 completed late-quiet searches. This makes first
searches the larger target by call count. A single retry can still cost
many nodes. These counters do not measure subtree cost, what happens if
a quiet is pruned, or how Clover handles the same moves.

## Next experiment

Measure the subtree cost and false-prune risk of **first searches of late
quiets at depths 1–3**, grouped by remaining depth, move rank, node type
and eval relative to alpha. Use a matched neutral sample and a deeper
reference on flaggable moves. Candidate signals need to save work
without losing too many real challenges. Treat the Clover misses as
diagnostic examples, and choose any candidate for games on separate
positions and openings. Keep the existing queue order.
