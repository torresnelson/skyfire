---
name: skyfire-tuning
description: Tune or fix the physics and game feel of Skyfire - ship speed, drag speed, shot and bullet speeds, fire gaps, the danger table and its ramps, enemy speed and counts, boss hit points, hit boxes, scoring, new enemy or station pieces - and prove the result with numbers and tests. Use whenever the user says Skyfire feels too fast, slow, floaty, heavy, hard, easy, boring, or wants it "funnier"/"livelier", or reports a bullet passing through the ship, something getting stuck, or a hit not registering.
---

# Tuning Skyfire physics and feel

Feel lives in named constants in `crates/skyfire-core` (mostly
`src/lib.rs`), and the bevy game (`games/skyfire`) only draws it. So
tuning is: change constants or geometry in the core crate, prove with
arithmetic and a test that nothing broke, then adjust drawing, sounds
and docs.

## How the simulation works

- Logic advances in fixed steps of 1/60 s (`sandbox_ui::clock::steps_due`,
  at most 4 catch-up steps per frame). Every speed is **pixels per step**,
  every acceleration pixels per step squared. Never use frame time in logic.
- `Field::step(held)` moves everything in `SUBSTEPS` (4) equal parts and
  checks collisions after each part, so nothing passes through anything.
  The ship's hit core is a circle of `SHIP_HIT` (3 px); enemy bullets
  are circles of `BULLET_R` (2 px).
- One danger level (0 to `DANGER_MAX`) drives the live curves: each row
  of the danger table (`BULLET_SPEEDS`, `FIRE_GAPS`, `ENEMY_SPEEDS`,
  `EXTRAS`) rises level by level, and the run ramp (`RISE_MAX`,
  `RISE_HALF`) and the in-sector ramp (`SURGE_MAX`, `SURGE_STEPS`) add
  to it.

## Rules of thumb (worked out the hard way)

- **Coupled constants.** Bullet speed is capped just over the ship's own
  speed (`BULLET_SPEED_MAX` against `SHIP_SPEED`), and nothing fires
  from closer than `SAFE_FIRE_DISTANCE`, which must leave at least
  `REACTION_STEPS` at the fastest bullet. Check every cap against every
  source of speed (danger rows, ramps, revenge bullets, items).
- **Reaction arithmetic.** Steps to react = distance / speed: at
  `SAFE_FIRE_DISTANCE` 64 px and 2.8 px/step a bullet takes 23 steps,
  just over the 20-step reaction. Do the sum for every new attack.
- **Scale the family.** Speeding up enemies or bullets means rechecking
  fire gaps, `BULLETS_READABLE` (48 on the field at once) and sound
  thresholds, or the screen floods and cues blur.
- **Gaps vs ship.** Walls, formations and bullet fans must leave gaps
  either clearly wider than the ship's hit core plus a bullet (it slips
  through) or clearly closed, never about equal. Compute them from the
  coordinates.
- **Hits cover the whole path.** A pickup, sensor or hit box must cover
  every position the centre can take through it in one substep, not just
  the middle.
- **Tunnelling.** Per-substep motion must stay well under the thinnest
  contact distance (`SHIP_HIT` plus `BULLET_R`); `DRAG_SPEED` is capped
  for this reason (`per_part_motion_is_well_under_the_thinnest_contact`).
  Fast new sources of speed need more substeps or a clamp.

## Workflow

1. **Measure first.** Read the constants and say the current numbers.
   For a feel complaint, quantify it (steps to cross the field, steps from
   a gun to the ship, bullets on screen at the worst moment) before
   changing anything.
2. **Change constants or geometry** in the core crate, with a short doc
   comment on each constant saying what it means in play.
3. **Probe** with a throwaway test when the arithmetic is not obvious:
   drive the real `Field` with the test helpers in
   `crates/skyfire-core/src/tests.rs` (`dodge`, `dodge_stage`) and the
   bots in `tests/bots.rs`, print what you need, run with
   `cargo test -p skyfire-core <name> -- --nocapture`, then delete the
   probe. Do not leave print-only tests in the repo. For curves over many
   seeds use the `#[ignore]` probe `probe_metrics` (see `skyfire-balance`).
4. **Pin the new behaviour** with a real test that fails on the old
   constants (e.g. "a dart takes at least N steps from the top to the
   ship's zone"). Keep the guard tests green; above all the dodge tests
   (`every_wave_and_boss_attack_can_be_dodged_on_the_first_stages`,
   `..._at_danger_max`, `..._at_danger_max_in_cadet`,
   `every_seed_can_be_dodged`) and
   `per_part_motion_is_well_under_the_thinnest_contact`. Run them after
   any speed or geometry change.
5. **Wire the game crate**: drawing for new pieces (both portrait and
   landscape layouts; `every_screen_draws_in_both_layouts` must pass),
   banners, sounds (see `skyfire-sound`).
6. **Update docs**: README blurb and controls, crate `description`s,
   module docs.
7. **Record it**: for anything beyond one constant, write
   `plans/claude/<name>.md` with a table of constants (old, new, why) and
   the arithmetic that justifies them, so the next tuning starts from
   reasons rather than guesses.
8. Run the checks (`skyfire-checks`).

## Making Skyfire "funnier"

Prefer additions that create choices and feedback over raw speed: an
enemy worth chasing for a bonus, a risky pickup, a chain or multiplier,
a boss part to break for extra points, distinct sounds and short banners
for events. Each needs scoring constants, a test for its rule, the dodge
tests kept green, and its own sound.
