# Skyfire mechanics audit (2026-12-13)

Game designer's pass on rules, numbers and content, on `master` 345c9db.
Graphics, HUD, QA and the overall verdict are other agents' reports;
the rubric lines for those areas are scored lightly here and deferred.

Skyfire is an endless zone-by-zone vertical shooter with a roguelite
build (3 gun families, 21 passives, 5 actives, 6 synergies, 3 curses),
a lane map per zone, a 3-phase zone boss, and a BANK or DIVE gate with
compounding FRACTURE cards. The core verb is sound and the
moment-to-moment numbers are careful (every bullet's reaction time is
argued in a doc comment). The biggest gaps are at the two ends of a run:
**the first zone is the deadliest part of the game**, and **after zone 3
the climaxes stop changing** (3 boss kinds, no new boss rule, and the
danger curve clamped flat). In between, the score has grown so many
sources and multipliers that it no longer tells a clear story.

## Facts

All steps are 1/60 s; speeds are px a step. Sources are in
`crates/skyfire-core/src/`.

### Moment loop

| Number | Value | Source | In play |
|---|---|---|---|
| `SHIP_SPEED` | 2.5 | lib.rs:113 | crosses the 224 px lane in 90 steps (1.5 s) |
| `DRAG_SPEED` | 5.0 | lib.rs:120 | touch drag, twice the keys |
| `SHIP_HIT` | 3 px core | lib.rs:110 | on a 16 x 16 sprite: generous |
| `PLAYER_TOP` | 140 | lib.rs:125 | ship lives in y 140 to 310 |
| `FIRE_COOLDOWN` | 6 | lib.rs:146 | 10 volleys a second |
| `MAX_LEVEL` | 1 | lib.rs:149 | the gun has two levels only (0, 1); a lost ship drops one (lib.rs:6385) |
| `BULLET_SPEEDS` | 1.6 to 2.8 | lib.rs:230 | top bullet just over the ship |
| `FIRE_GAPS` | 100 to 38 | lib.rs:234 | |
| `SAFE_FIRE_DISTANCE` | 64 | lib.rs:243 | 23 steps at 2.8: over `REACTION_STEPS` 20 |
| `DART_SPEED` x `ENEMY_SPEEDS` | 2.0 x 1.0 to 1.45 | lib.rs:249, 331 | |
| Dart box | 14 x 12 | lib.rs:1291 | the whole sprite rams |
| `REVENGE_ZONE` | 3 (spite fliers from leg 4) | lib.rs:613, 647 | every flier fires one aimed bullet as it dies, unless within 64 px |
| `QUICK_LINE`, `QUICK_MUL` | y <= 200, x3 | lib.rs:882-886 | flying high pays |
| `CHAIN_LOW_DRAIN` | 2 | lib.rs:890 | below the line the chain gauge drains twice as fast |

### Leg and zone loop

| Number | Value | Source |
|---|---|---|
| `zone_danger` | 2 a zone + legs 0,1,1,2, capped at `DANGER_MAX` 10 | zone.rs |
| Plateau | base 10 from zone 5 leg D | zone.rs `PLATEAU_ZONE` 6 |
| Run ramp, sector ramp | +1.5 (`RISE_HALF` 120 s), +1.0 over 60 s | lib.rs:257-263 |
| Gear | +0.75 danger per power past free (1, or 3 before leg 3), max +2 / +3 | lib.rs:286-304 |
| Gear on bosses | +10 % HP per power past free, max +50 % | lib.rs:310, 3885-3889 |
| Zone boss HP | 150 hits + 60 a zone, flat from zone 6 (450) | zone.rs |
| Armour cap | least fight 30 s (26 s zones 1-2), -2/3 s per rank past 6, floor 12 s | lib.rs:506-526 |
| Phases | 3 of `PHASE_STEPS` 900 | lib.rs:532-540 |
| Boss kinds | 3 (CORE, CARRIER, LANCER); 2 attacks, a third from zone 3 | lib.rs:1909-1960 |
| Champions | 3 numeric tints (EMBER, QUICK, GILT) via an optional beacon | lib.rs:1835 |
| New enemy kinds | STACKER zone 4, WALLER zone 6, regroup zone 8 | stages.rs:430, lib.rs:410 |
| SURGE | from zone 4, every fight leg, 15 s window | surge.rs |
| Fractures | 4 cards, 10 ranks, x1.5 each compounding (x58 all) | fracture.rs |
| Bank bonus | 30 000 x gate x (ships + 1), x2 at a rung, x multiplier | zone.rs |

### Score sources (a run)

Kill points (100 to 800), chain x2/x3/x5, quick x3, wipe awards, chain
tally, boss points, warden NO-HIT, zone NO-HIT, time bonus, NO MISS,
NO BOMB, surge pot, item points, scrap points, full-stock points,
champion pay x2, escape share, depth x(1 + 0.25 a zone), fracture
x1.5^n, bank bonus. About 20 rules.

## Measurements (throwaway probes, deleted)

Release builds in the session scratchpad, never in the repo.

- `probe_zones`, 40 seeds, DIVE policy: runs **ending in zone 1** are
  16/40 greedy, 15/40 aiming, 8/40 safe and 40/40 for the lapsing
  pilot (the greedy bot with 60 % lapses, the nearest model of a
  newcomer). Survivors of zone 3 mostly fly deep: greedy reaching zone
  3 to 8 is 19, 16, 16, 14, 11, 8.
- `probe_metrics`, 40 seeds: ships lost per fight in lap 1, greedy,
  s1 **1.15**, then 0.53, 0.45, 0.48, 0.42, 0.55, 0.30, 0.35; aiming s1
  1.02 then 0.37 to 0.74. Lapsing pilot: **first loss 6.8 s, run 38 s**,
  27/40 runs end in sector 1. Gun at level 0 for 84 % of greedy sector
  1 combat.
- Risk per run: geometric mean greedy/safe **1.02** (greedy higher on
  22 of 40 seeds), though score a minute is 1.67.
- Score spread: greedy mean 15.1 M against median 313 k (48x); aiming
  23.2 M against 171 k (135x).
- Hit causes (a scratch copy of the core logging the nearest bullet or
  enemy before each hit, 60 seeds, about 2 100 hits):

| Pilot | Zone 1: dart rams | Zone 1: bullets | Zone 3+: revenge bullets |
|---|---|---|---|
| Greedy | 86 of 150 (57 %) | 59 | 216 of 329 (66 %) |
| Aiming | 79 of 148 (53 %) | 66 | 239 of 357 (67 %) |
| Lapsing | 123 of 196 (63 %) | 69 | (never got there) |
| Safe | 3 of 95 (3 %) | 90 | 162 of 334 (49 %) |

  Bots park under the lowest enemy (`hunt_point`, tests/bots.rs:342),
  so the ram share is partly a bot habit; but the scoring pays a human
  for the same line (quick kills above y 200, chain drain below it).
  Bots also dodge better than people and never learn.

## Family features

| Feature | Present |
|---|---|
| Pause | yes (`P`, esc in the browser) |
| Sound and mute | yes (`M`, sound button) |
| Saved best | yes, per mode, plus DAILY's own and the LOG |
| Screenshots test | yes |
| Both layouts | yes |
| Touch and keys | yes, both start, play, pause and restart |
| Title and game over | yes (the hangar hub, game over with HANGAR and FLY AGAIN) |

## Scores

| Area | Score | Evidence |
|---|---|---|
| First 10 seconds | 2 | Leg A of zone 1 draws its first block uniformly from 11 eligible ones (`plan_from`, stages.rs:656; `from` 0 includes gunships, turret rows and triple columns), at gun level 0; lapsing pilot's first loss at 6.8 s; zone 1 ends 40 % of greedy runs. Help shields (help.rs) patch this for real newcomers, but the shape is wrong underneath |
| Core verb feel | 4 | 1.5 s to cross, 10 shots a second, a 3 px core, 4 substeps, bullets capped near ship speed; three guns that feel different |
| Readability | 3 | Revenge bullets are born inside explosions and are 2/3 of deep hits; names collide (boss attack FAN against gun FAN; DANGER 0-10 then 11-16). Visuals deferred to ui-expert and gfx-agent |
| Fairness | 3 | Strong guards (`SAFE_FIRE_DISTANCE`, `DEFUSE_MARGIN`, dodge tests); but the run's opening kills by ramming and the deep game mostly by revenge bullets |
| Difficulty curve | 2 | Inverted at the start (sector 1 loses twice the ships of sectors 2 to 8); from zone 5 leg D the danger clamps at 10, so the run ramp, sector ramp, gear and the after-death ease all stop moving (`difficulty`, lib.rs:3352); from zone 3 every zone boss is one of three second forms |
| Risk and reward | 3 | Many good levers (quick kills, chain drain, BANK/DIVE, beacon, surge pot, NO-HIT), but risky play pays 1.02x per run; at run scale the multipliers, not the risk, decide the score |
| Feedback and juice | 4 | Every event has a sound and banner (deferred to the critic) |
| Scoring and replay | 3 | DAILY, medals, heat, bests per mode are strong hooks; the score itself is ~20 rules and a 48x to 135x mean/median skew |
| Presentation | 4 | Hangar, banners, gate card (deferred) |
| Sound | 4 | Deferred |
| Touch | 4 | Relative drag, auto-fire, bottom buttons (deferred) |
| Layouts | 4 | Deferred |
| **Total** | **40 / 60** | |

## Strengths to keep

1. The core verb and its arithmetic: every attack's warning is derived
   from `REACTION_STEPS`, caps are tied to ship speed, and the dodge
   tests prove it.
2. BANK or DIVE: a real end-of-zone choice with stakes printed on the
   card, plus a save that respects a phone session.
3. Teach, test, twist is done properly for the late kinds (STACKER
   zone 4 alone, zone 5 with columns, zone 7 led by an elite;
   `LATE_BLOCKS`, stages.rs:441) and for revenge fire (spite fliers
   first, `SPITE_SHARES`).
4. Synergies change rules, not numbers (`synergy.rs`): the right kind
   of build depth.
5. No power meta-progression: the hangar unlocks docks, guns, heats
   and panels, never stats. Fair for score chasing.

## Improvements (ranked by fun per line)

### 1. An authored opening for zone 1 leg A (S, core)

- **Change**: the run's first 10 s always teach the verb: a lone vee
  of darts (no fire) at 1 s carrying the first FAN pod, a second vee,
  then the free draw. Reuse `teach_block` (stages.rs) for zone 1 leg 1
  as it already does for the late kinds; hold gunships and turret
  rows (`from` 0 today) out of leg A's first 20 s.
- **Why**: first 10 seconds (2 -> 4); principles 2 and 3.
- **Proof**: a test that every seed's zone 1 leg A opens with the
  teach block and its drop; `probe_metrics` lapsing first loss 6.8 s
  -> 20 s or more, greedy sector 1 ships lost a fight 1.15 -> 0.6 or
  less, and level 0 share in sector 1 0.84 -> 0.4 or less.

### 2. Teach the high line before charging for it (S, core)

- **Change**: no quick-kill bonus and no `CHAIN_LOW_DRAIN` on run leg
  1 (or until the gun first reaches level 1). The risk rule arrives
  once the player can shoot a column down.
- **Why**: fairness and difficulty curve; 57 % of greedy and 63 % of
  lapsing zone 1 hits are dart rams, caused by flying high under
  columns with a single-shot gun. Teach, then test.
- **Proof**: zone 1 ram share under 30 % for greedy and lapsing in the
  scratch hit-cause probe; the `cadet_teaches_the_chain` and chain
  share tests stay green.

### 3. Revenge bullets: a visible birth and a lighter start (S to M, both)

- **Change**: a revenge bullet appears as a harmless spark for 6 to 8
  steps at the death point, then launches (a visible "it will fire");
  draw it in its own hollow shape so it never hides in the blast.
  Start `REVENGE_MAX` at 4 in zones 3 and 4, 6 from zone 5.
- **Why**: readability and fairness; it is 66 % of greedy and 49 % of
  safe hits from zone 3: the game's main killer should be its most
  readable bullet. Principle 5 (telegraph).
- **Proof**: a core test that a revenge bullet cannot hit within its
  spark steps; revenge share of hits under 45 %; dodge tests green;
  a screenshot of a wiped vee.

### 4. Drop the gear tax on boss hit points (S, core)

- **Change**: remove the `GEAR_HP_DIV` / `GEAR_HP_OVER_MAX` scaling in
  `start_boss` (lib.rs:3885). The armour cap and its rank yield already
  set the fight's length; the HP tax works against the round 17 fix
  ("the boss yields to the build").
- **Why**: fewer rules that cancel each other (principle 13); the
  build is felt at the boss (critique round 17, item 1).
- **Proof**: `probe_boss_build`: kill time falls monotonically with
  rank in zones 3 to 10; warden fights stay inside `WARDEN_TIMEOUT`.

### 5. Breakable boss guns (M, both)

- **Change**: each boss kind carries two gun parts, one per attack;
  shooting a part off ends that attack for the fight and pays a part
  bonus; the hull takes the rest. Phases become "which gun is left",
  not only HP lines. This is the endless design's own modular boss
  (`skyfire-endless-design.md` section 3.1), not built yet.
- **Why**: risk and reward and difficulty curve: target choice inside
  the boss fight, so a strong build and a skilled pilot change the
  fight instead of waiting on a clock.
- **Proof**: a test that a broken part's attack never fires again; a
  probe of part-break share by bot and kill time against rank.

### 6. Keep a breath at the plateau (S, core)

- **Change**: let the lost-ship ease (`EASE_AMOUNT`) and the sector
  ramp reach below `DANGER_MAX` at the plateau: the clamp in
  `difficulty` floors at the base, which is 10 from zone 5 leg D, so
  deep zones have no rhythm from the danger at all.
- **Why**: difficulty curve as rhythm (principle 7).
- **Proof**: a test that in zone 7 the danger reads 9 for
  `EASE_STEPS` after a lost ship and rises across a leg.

### 7. A score that tells one story (S to M, both)

- **Change**: fold NO MISS and NO BOMB into the NO-HIT prize; show one
  combined multiplier (depth x fractures) on the HUD; past fracture
  rank 3 add +0.5 a rank instead of compounding x1.5. Target: risky
  play pays 1.5x per run (not 1.02x) and mean/median under 20x.
- **Why**: scoring and replay; principle 9 (clear values) and 13.
- **Proof**: `probe_metrics` risk per run and the zone probe's
  mean/median; tests on `multiplier_milli`.

### 8. New climaxes for the deep run (L, both)

- **Change**: one rule per boss from zone 3 instead of a borrowed
  attack (FLEES, SPLITS, a cage that holds an item: the design doc's
  list), and a named finale at OUTER DARK and THE SEAM (tile and
  palette swaps of existing hulls).
- **Why**: from zone 3 a 20-minute run meets the same three bosses;
  variety by recombination, principle 11.
- **Proof**: a boss-content test per rung; the critic's re-read.

## Not now

- More gun levels (`MAX_LEVEL` 1): the build grows through items and
  synergies, and the round 8 cap was probed; revisit only if item 1
  still leaves sector 1 at level 0.
- Two-player modes: no room on a phone field; DAILY covers the
  shared-score hook.
- A new enemy family: the roster (9 kinds) is enough; bosses are the
  thin part.

## For game-tester (not design)

- `crates/skyfire-core/Cargo.toml` still describes "a route of eight
  sectors" (stale since zones).
- Spite fliers fire in zone 2 (44 revenge hits there in the probe):
  intended by `SPITE_SHARES`, worth one look on a real screen.
