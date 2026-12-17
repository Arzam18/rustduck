# CCI rating and CCRL mapping, 2026-12-16

**Purpose.** What the first external rating says about Rustduck 1.0: its position on the
Computer Chess Index (CCI) tables, peer comparison, and an empirical CCI to CCRL Blitz
mapping.
**Status.** Research note, not a rating. CCI is not on the CCRL scale and the mapping
below is empirical.

## CCI, E1 table (snapshot 16 Dec 2026, 15:20 UTC)

Source: <https://computer-chess-index.github.io/cci/CCIRatings2.html>, the "Elo Ratings E1"
table (Ultra 7 265T at 1.50 GHz, E-cores; the page's public headline ordering), fetched
16 Dec 2026. Per-engine JSON: `computer-chess-index/cci` -> `engines/Rustduck.json`
(generated 16 Dec 06:46 UTC).

Rustduck is listed as **1.0** (published 2026-12-13; engine commit `c4d4828`).

| TC | cElo | Games | +/- | Score | Avg opponent | Entries above |
|---|---:|---:|---:|---:|---:|---:|
| STC (8.0+0.08 s) | 3258 | 208 | 36 | 54% | 3201 | 43 (44th of 331) |
| LTC (60.0+0.60 s) | 3472 | 252 | 33 | 61% | 3312 | 48 (49th of 326) |
| VLTC (2m24+1.12 s) | 3492 | 238 | 35 | 63% | 3310 | 57 (58th of 317) |

- VLTC draws 66%. The P1 (P-core) calibration in the JSON reads 3395 / 3549 / 3541
  (STC/LTC/VLTC): a separate hardware calibration, not the public E1 table.
- Rank context in the same snapshot: the top 50 starts at 3222 (STC), 3467 (LTC),
  3533 (VLTC); the top 10 at 3414 / 3591 / 3627. Rustduck is 36 above the STC top-50
  cutoff, 5 above the LTC one, 41 below the VLTC one, and 135 below the VLTC top-10 line.
- Percentiles: top 13.3% (STC), 15.0% (LTC), 18.3% (VLTC).

## Peers (E1, VLTC cElo)

| Engine | CCI VLTC | Rustduck gap |
|---|---:|---:|
| Coda 0.9.5 | 3634 | -142 |
| Incipit 0.7.0 | 3615 | -123 |
| Astra 7.0 | 3598 | -106 |
| Clover 9.1 | 3590 | -98 |
| Ironrook 1.2.0 | 3515 | -23 |
| Prune 4.0.1 | 3505 | -13 |
| Revenge 4.0.7 | 3501 | -9 |
| Cataphract 1.5.1 | 3498 | -6 |
| **Rustduck 1.0** | **3492** | |
| Avalanche 5.0.0 | 3487 | +5 |
| Titan 1.1 | 3486 | +6 |
| Chessenger 4.2 | 3483 | +9 |
| Koivisto 9.0 | 3460 | +32 |

- Time-control pattern: ahead of Ironrook 1.2.0 at STC (+37) and LTC (+20) but behind at
  VLTC (-23); ahead of Koivisto 9.0 at all three (+49 STC, +70 LTC, +32 VLTC).
- The Clover gap (-98 at VLTC) agrees with the direct matches: -90.0 at 60+0.6
  (13 Dec) and -68.9 at 10+0.1 (15 Dec, 792 games).

## Mapping CCI to CCRL Blitz 1CPU

Method: exact engine+version matches between the CCI E1 table and the CCRL Blitz 1CPU
list (computed 12 Dec 2026, 908 entries), restricted to CCI cElo >= 3000 and fitted by
ordinary least squares. CCRL Blitz is 2'+1" on an i7-4770K, closest to CCI VLTC
(2m24+1.12s).

| CCI TC | n | fit | R^2 | RMSE | Rustduck CCI | Predicted CCRL |
|---|---:|---|---:|---:|---:|---:|
| VLTC | 77 | CCRL = 776.9 + 0.8247*CCI | 0.977 | 23.1 | 3492 | 3657 |
| LTC | 74 | CCRL = 1097.3 + 0.7444*CCI | 0.974 | 22.3 | 3472 | 3682 |
| STC | 50 | CCRL = 2065.0 + 0.4987*CCI | 0.918 | 19.6 | 3258 | 3690 |

- **Use the VLTC mapping: ~3657, i.e. ~3650-3660 CCRL Blitz.** The immediate CCI
  neighbours (CCI 3472-3506) have actual CCRL 3630-3663, median 3653; on the 908-entry
  CCRL Blitz 1CPU list that is about #51-#59 (3655 = #54).
- The STC prediction (3690) is not an estimate: its slope is much flatter (0.499 vs
  0.825) and STC (8+0.08) is much faster than CCRL Blitz. Use STC only for relative
  ranking and peer comparison.
- Robustness: a looser re-match (n=73) gives 800.5 + 0.8179*CCI, R^2 0.977, RMSE 23.0,
  prediction 3657. Worst residual is Quirky 3.0 (+142 Elo); removing it moves the
  prediction by less than 1 Elo.
- Cross-checks: our own ladder read 3677 [3662, 3692] on 15 Dec (`738bc4c`) — CCI is
  15-25 lower, consistent with the ladder being slightly optimistic. The Clover gap
  agrees within ~8 Elo (-98 CCI vs -90 direct).
- No fixed CCI-to-CCRL offset exists. CCI's own METHODOLOGY.md says external validity
  is not established, the 1.35 scale factor is empirical, and it notes scale compression.

## Other lists (checked 16 Dec 2026)

- Not listed yet: CCRL Blitz 1CPU (computed 12 Dec), CCRL 40/15 (14 Dec), CEGT (13 Dec),
  Ipman Chess R9 7945HX AI & Experimental list (16 Dec) and 10s+1s list (3 Dec), IJCCRL.
- JCER / Chess Engines Diary covered Rustduck 1.0 in its 15 Dec new-engine pack; no
  JCER rating yet.
- So CCI was the only external list with a rating at the time of the check.

## Sources and saved snapshots

- CCI ratings: <https://computer-chess-index.github.io/cci/CCIRatings2.html>; engine
  list <https://computer-chess-index.github.io/cci/EngineDetails.html>; per-engine JSON
  <https://raw.githubusercontent.com/computer-chess-index/cci/main/engines/Rustduck.json>;
  methodology <https://github.com/computer-chess-index/cci/blob/main/METHODOLOGY.md>.
- CCRL Blitz 1CPU: <https://computerchess.org.uk/ccrl/404/cgi/compare_engines.cgi?class=Single-CPU+engines&print=Rating+list&cross_tables_for_best_versions_only=1>
  (computed 12 Dec 2026).
- Snapshots and the regression charts are on the gateway in
  `~/.hermes/cache/scratch/`: `cci-ratings2.html`, `cci-rustduck.json`,
  `ccrl-blitz1-now.md`, `cci-ccrl-regression.svg`, `cci-stc-ccrl-regression.svg`.
