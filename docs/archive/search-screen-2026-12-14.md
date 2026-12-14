# Search screening results, 14 December 2026

Five arms completed 2,000 games each between 14:01 and 18:15 UK.
All processes exited successfully. The runner checked 1,000 unique
opening FENs, reversed colours, scores and terminations. See the
[paired results](search-screen-2026-12-14.csv) in half-point units
(0 loss, 1 draw, 2 win) from each arm's perspective.

Use 8e40e9b against de18f78, runner d8b9438, x86-64-v3, one thread,
Hash 16, 200k reported nodes per move, book off, no tablebases.
UHO_Lichess_4852_v1.epd seed 1412267, CI draw and resignation settings.
The control shifts the aspiration window from 30 to 31 cp. This can
change the search. Its result is a noise comparison, not a known zero.

| Arm | W–D–L | Fixed-node Elo ± approximate 95% half-width vs base | Paired score difference vs control, percentage points |
|---|---|---:|---:|
| Control | 462–1104–434 | +4.86 ±8.04 | |
| Depth-two child eval | 473–1087–440 | +5.73 ±7.81 | +0.13 ±1.62 |
| History protection | 454–1079–467 | −2.26 ±8.04 | −1.03 ±1.64 |
| Extra late reduction | 447–1094–459 | −2.08 ±7.97 | −1.00 ±1.58 |
| Adaptive aspiration | 490–1040–470 | +3.47 ±8.20 | −0.20 ±1.66 |

Fastchess supplies the Elo columns. For the last column, subtract
control from candidate within each opening after averaging both
colours, then take the mean and 1.96 standard errors over openings.
All four differences include zero. None met the preselected +8 Elo
screen. No strength queue entry. The experiment had little ability
to distinguish small gains and does not establish that the effects
are zero.

The earlier 128-game pilot favoured root-close, which later failed
CI at −4.28 over 6,336 games. Use small pilots only as tie-breakers.
The root trace showed good coverage of observed challenges but only
one position with missed challenges on replay. Diagnosing where moves
are lost cannot establish that extra search pays for itself.
