---
name: skyfire-level-design
description: Design, build and validate Skyfire's levels - sectors, wave blocks and stage scripts, station layouts, zone lane maps and bosses - for pacing, sightlines, obstacles, player guidance, teach-test-twist ordering and difficulty order, as spawn tables and seeded generators in skyfire-core, proven playable with dodge tests, bots and seed sweeps. Use whenever the user wants new stages, sectors, waves, stations, route nodes, a generator change, or says levels are too easy, too hard, samey, confusing or badly paced in Skyfire.
---

# Level design in Skyfire

A level is a lesson and a test: it introduces, combines or twists the
game's elements, in a layout that guides the eye, at a pace that builds
and releases tension. In Skyfire every level is data or a seeded
generator in `crates/skyfire-core` and every level is proven playable by
a test.

## Where levels live

Read the format before designing; reuse it, never invent a second one.
Everything is drawn from the run's seed, so a seed gives the same level
every time.

- **Stage scripts** (`crates/skyfire-core/src/stages.rs`): blocks of
  waves from the `BLOCKS` catalogue (and `LAP_BLOCKS`), picked within
  a danger budget (`BUDGETS`), paced between `FIRST_CUE` and `LAST_CUE`
  with gaps of `GAP_MIN` to `GAP_MAX` steps, mirrored and shifted, with
  elites and `DROPS`; `STAGE_STEPS` of waves, then the boss.
- **Stations** (`station.rs`): the decks under the fight, laid out on a
  `TILE` grid `COLUMNS` wide and `PLAN_ROWS` long from the stage's
  `Theme`, with open space (`GAP_MIN` to `GAP_MAX` rows) between
  structures and every ground turret on hull.
- **Lane maps** (`route.rs`): a zone of `ZONE_LEGS` legs, nodes in
  `LANES` (fights, nests, docks), links that never cross, the zone boss
  last.
- **Zones and gates** (`zone.rs`, `fracture.rs`): the danger climb per
  zone, gates, rungs, fractures.
- **The danger curves** (`lib.rs`): `zone_danger`, `difficulty`,
  `fire_gap`, `enemy_speed`, `extra_enemies`, `boss_hp` (see
  `skyfire-tuning` and `skyfire-balance`).

## Design a level

1. **Purpose in one line**: what this level teaches or tests ("first
   sector with ground turrets", "first wave with splitters").
2. **Sketch** it as an ASCII map or a spawn timeline in the plan, before
   code. A timeline is a table: step or wave, what appears, where, why.
3. **Teach, test, twist**: a new element appears first alone and safe,
   then under pressure, then combined with a known one. Never introduce
   two new things at once.
4. **Guidance**: the goal or the way forward is visible or hinted by
   layout, colour and contrast (bright goal pads, a lit path, pickups
   leading along the safe line). Players read left to right and top to
   bottom first; on a phone the bottom of the screen is under thumbs.
5. **Sightlines and warning**: the player sees a threat before it can
   hit (spawn at a visible edge, a warning flash, a scrolling lead
   distance of at least the reaction time: about 20 steps times the
   scroll speed in px per step).
6. **Pacing**: alternate intense and calm sections; end on a high point;
   give a breather after a hard level (each sector restarts the surge
   ramp). For generated stations and scripts, vary the spacing in a
   rhythm instead of uniform randomness.
7. **Fit the screen**: the 240 x 320 field fits both layouts; nothing
   important hides under the HUD or touch buttons, and threats enter
   from a visible edge.
8. **Difficulty order**: place the level in the sequence by measured
   difficulty (bot survival, hits taken, the `probe_metrics` medians),
   not by feel.

## Prove it is playable

Every level ships with a test that it can be completed and is fair:

- **Waves and bosses**: the dodge tests in
  `crates/skyfire-core/src/tests.rs` stay green
  (`every_wave_and_boss_attack_can_be_dodged_on_the_first_stages`,
  `..._at_danger_max`, `..._in_cadet`, `every_seed_can_be_dodged`); curves
  are monotonic where intended and capped
  (`later_stages_are_harder_up_to_fixed_caps`); spawns never exceed
  what the screen (`BULLETS_READABLE`) and the player's fire rate can
  handle (show the arithmetic).
- **Generators**: sweeps over many seeds prove every station and lane
  map is sound: `a_station_plan_is_the_same_for_the_same_seed`,
  `stations_come_and_go_with_open_space_between`,
  `every_turret_rides_on_station_hull`,
  `legs_follow_the_map_harder_each_zone_to_the_boss`; the start easy.
- **Layouts**: `every_screen_draws_in_both_layouts` passes; take
  screenshots of new levels (`skyfire-pixel-art`) and look at them.

## Level select and progression

- Unlock order follows difficulty; keep bests and progress with
  `sandbox_ui::storage` (Skyfire's save lives in `skyfire-core`'s
  `save.rs`).
- Name sectors and nodes short and in upper case (the 5x7 font has no
  lower case; check with `text::drawable`; `NODE_NAME_MAX` is 8).
- The run is endless by zones; laps and fractures are the harder
  modifiers, and BANK at a gate is the ending with its bonus.

## Record it

Add the level's purpose, sketch and measured difficulty to Skyfire's
design doc in `plans/claude/`, then run
`skyfire-checks`.
