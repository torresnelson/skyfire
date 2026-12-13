# Skyfire graphics review, 2026-12-13

By `gfx-agent`. Review only: no art or code changed. Look reviewed:
the default retro 8-bit look (`Look::Retro8`), against
`plans/claude/skyfire-retro8.md`, `pixel-principles.md` and the
`skyfire-pixel-art` rules. Every finding is labelled **observed**
(seen in a screenshot, or measured) or **inferred** (read from code
and numbers, not seen moving).

## Evidence

Scratch folder, not in the repo:
`/tmp/claude-1001/-home-nelson-repos-personal-skyfire/8eefda69-f023-481c-aee5-0ae920b28fe9/scratchpad/gfx/`

- `shots/`: the `screenshots` test (`shots.sh skyfire`), 432 retro
  screens and 432 `hibit-*` screens, both layouts, PPM and PNG.
- `sheets/`: the views used below.
  - `p-play.png`: title, playing, danger, danger 12, boss.
  - `p-boss.png`: CORE, CORE II, CARRIER, LANCER II, blasts.
  - `p-field.png`: boss at danger 12, warning, cast, mines, elites, decks.
  - `p-meta.png`: hangar, map, gate, game over, tally, armory, shop.
  - `l-play.png`: landscape title, play, boss and decks.
  - Crops: `crop-d10-top-4x.png`, `crop-d10-mid-4x.png`,
    `crop-blasts-4x.png`, `crop-bosscore-6x.png`,
    `crop-bosscarrier-6x.png`, `crop-refinery-4x.png`,
    `crop-outpost-4x.png`, `crop-mines-4x.png`, `crop-cast-4x.png`,
    `logo-ship.png`.
  - `d10-grey.png` (greyscale) and `d10-cvd-pair.png` (colour next to
    a deuteranopia preview, a simple matrix, not Machado) of the
    busiest screen, `portrait-sky-d10`.
- `lum.py`: WCAG luminance ratios of master colour pairs.
- A census of colours on all 432 retro PPMs: 0 off-master colours. At
  most 40 colours on one screen, of the 43 in the master
  (`warning`, `warning-text`, `sky-d10-boss`).

## Strengths (observed)

- **Palette discipline.** Every retro pixel is a master colour, and
  nothing is blended. Art sits on one grid at scale 1. Text is at
  scale 1 or 2. No hi-bit ramp colour leaks into any retro screen.
- **Enemy bullets.** The pellet is a MAGENTA rim, an ORCHID body, a
  2 to 4 px WHITE core and the black keyline. It is the clearest thing
  on every backdrop, the refinery deck included
  (`crop-refinery-4x.png`). In greyscale it still reads by its core
  (`d10-grey.png`).
- **Cast silhouettes.** The dart chevron, sweeper saucer, hunter hood,
  gunship trident, turret ring, freighter crates and layer manta are
  distinct black shapes at 1x (`crop-cast-4x.png`).
- **Bosses.** Tile-built hulls with a clean light from the top left.
  Rest, scorched-broken and open-core states read at 6x
  (`crop-bosscore-6x.png`). Second forms are palette and tile swaps, as
  the plan asks.
- **Logo and ship.** The logo has graded SKY and FIRE words, keyed in
  black (`logo-ship.png`). The ship is a crisp silver and blue
  fighter, cool against warm enemies.
- **Explosions.** Hand-made frames with tumbling debris, spark crosses
  and dithered smoke that clears (`crop-blasts-4x.png`).

## Problems, ranked by what a player sees

### 1. The player and hazards collide in value and under deuteranopia

**Observed** (palette maths, `lum.py`; `d10-grey.png`,
`d10-cvd-pair.png`).

The ship's body is SILVER (`palette/retro8/field.rs:18`). In plain
greyscale it measures:

| Against | Where | Ratio | Rule (GREY_APART 1.5) |
| --- | --- | --- | --- |
| Sweeper LEAF | `palette/retro8/cast.rs:27` | 1.03 | fail |
| Pellet body ORCHID | `field.rs:29` | 1.22 | fail (saved by the white core and keyline) |
| Waller GREEN | `cast.rs:60` | 1.41 | fail |

The dart's RED body and the pellet's MAGENTA rim are 1.08:1 apart,
with neighbouring hues. Darts fire from their noses, so a new pellet
sits on its dart (`crop-d10-top-4x.png`).

Under deuteranopia, four things all turn olive or yellow: darts,
sweepers, gold carriers and gold pods (`d10-cvd-pair.png`). Only
shape tells them apart.

Skyfire runs none of the kit's required checks. `grep` finds no
`check_grey_pairs`, `check_one_grid`, `check_still` or `dither_at` in
`games/skyfire/src`, and `game/tests/kit.rs` does not exist.

**Fix:**
- Move the sweeper's body down a step (FOREST, GREEN, LEAF, with a
  darker mid) or the ship's mid off SILVER.
- Give the waller a darker mid.
- Write `kit.rs` with `palette::grey_pairs()`, so the next change
  cannot regress.

### 2. Clutter and hierarchy at high DANGER

**Observed** (`p-play.png` panel 4, `crop-d10-top-4x.png`,
`crop-d10-mid-4x.png`, `p-field.png` panels 1 and 2).

- **The RAY beam outshines the threats.** It is a 12 px solid column
  of BLUE, SKY and WHITE, the brightest and largest shape on the
  field. It draws over score pop-ups and pods: the `15` is cut in half.
  This breaks "threats brightest".
- **Text collides on the field.**
  - The `QUICK` crest and `1200` overprint the `WARDEN` plate label.
  - `TOUCH AND DRAG TO FLY` sits over a danger-12 boss fight with
    pellets crossing it (`sky-d10-boss`).
  - `SHIELD GONE` covers the ship's row.
- **Score pop-ups compete with enemies.** They are SCARLET at scale 2
  and sit among the red darts.
- **Every enemy carries a 3 x 3 scarlet centre mark at danger 12.** It
  reads as noise rather than as a cue.

**Fix:**
- Thin the beam's solid core to 2 to 4 px, with a dithered or
  stepped edge.
- Draw pop-ups and pods above the beam.
- Hold field hints and plate tags while bullets are live (`ui-expert`).
- Use a pop-up colour off the enemy reds.

### 3. Dither is fixed to the screen on things that move

**Inferred** (code; no motion strip was captured).

These draw with screen-fixed `dither` while they scroll or move:
- deck shadows, `game/draw/retro8/deck.rs:76`;
- actor shadows, `game/draw/retro8/field.rs:113`;
- the nebula, `game/draw/retro8/backdrop.rs:228-231`.

Each 1 px move inverts the checker against its owner, so shadows boil.
The nebula's lean is also taken from the screen row
(`backdrop.rs:222`), so its shape flows through a fixed wave instead
of drifting as one cloud. This is principle 4, still open since
`pixel-principles.md` finding 3.

**Fix:** use `paint::dither_at`, anchored to the deck row, the actor's
top-left and the nebula's centre. Take the lean from `dy`, not `y`.

### 4. The large blast reads as a grey donut

**Observed** (`crop-blasts-4x.png`). From its youngest visible frame,
the large blast is a flat GREY disc in a scarlet ring. It has no hot
core or broken outline, so in motion it reads as a ring, not a
fireball. The fire colours (GOLD, CREAM) are also the pickups' and the
FAN shots' colours.

**Fix:**
- Hold one or two frames of a gold and cream core before the smoke
  shows.
- Break the disc's outline with billows.
- Shade the smoke from GUNMETAL to NIGHT with a lit top left, not one
  flat GREY.

### 5. Station decks look like flat grids

**Observed** (`crop-outpost-4x.png`, `crop-refinery-4x.png`,
`l-play.png`). Under the WINE ceiling the decks are one dark plate on
a regular 8 px grid of dash marks. They are near-invisible on a phone,
repetitive, and have no large forms: no bulkheads, no light pools, no
lit lips at scale. On the refinery, the RED darts fly over WINE and
EMBER, the same hue family. The 3:1 value holds, so this is a taste
point, not a defect.

**Fix:**
- Fewer, larger tiles: lit lips and girders, 16 to 32 px features,
  one window light per bay.
- Vary tile choice by a seeded hash so the grid stops repeating.
- Cool the refinery's plates (UMBER or BROWN) away from the darts.

### 6. The hit flash is weak on dark enemies

**Inferred** (code, `game/draw/retro8/cast.rs:118`). The flash uses
`master::flash`, one step lighter on each colour. On MAROON, SLATE and
FOREST bodies it barely shows. The skill's own note says to use
`Layers::draw_white` for the strong flash.

**Fix:** draw white for 1 to 2 steps, then the step-lighter palette.

### 7. Player colours turn up on enemies, and roles share ramps

**Observed** (palette files).
- The STACKER body `[SLATE, GREY, SILVER]` (`cast.rs:53`), the turret
  ring (`:42`) and the freighter hull (`:51`) use the ship's steel.
- SLATE, TEAL and MINT are the hunter's, the gunship's and the
  sweeper's dome (`cast.rs:29-36`), so three enemies share one ramp.
- The meta screens set text in six or more hues: gold, magenta, green,
  red, cyan and white on `gate-choose` (`p-meta.png`). The screen reads
  as a ransom note rather than one family.

**Fix:**
- Keep GREY, SILVER and WHITE for the player, its shots and its
  drones.
- Give the stacker a warm gun-metal (BRONZE or UMBER).
- Cap screen text at three roles: value WHITE, heading GOLD, warning
  RED.

### 8. Bosses are small and alike

**Observed** (`p-boss.png`, `l-play.png`). Hulls are 48 to 72 px on a
240 px field. CORE, CARRIER and LANCER are each a row of round
sockets on a wedge, told apart mostly by palette (red, green, teal).
Wardens are 24 to 32 px and read as big enemies.

**Fix** (needs `game-designer`): give each kind one silhouette
feature of its own. Examples: the carrier's open hangar mouth, the
lancer's long prow, the core's exposed ring. Hit boxes stay as they
are.

### 9. Most idles animate only their lights

**Observed** (frame census of `sprites/retro8/cast.rs`). The body
layers of HUNTER, GUNSHIP, LAYER, STACKER and WALLER have 1 unique
frame of 4. DART has 2. The motion is in the eye, guns and lights
layers. This is valid era practice, but below the plan's "4-frame
idles" (decision 7).

### 10. Hi-bit leftovers

- **Visual (observed):** none found. All 432 retro screens are
  master-only.
- **Structure (inferred):** retro art is found by the hi-bit rows it
  stands for (`retro8::twin_at`). For example, `wall.rs:159` builds a
  `RampSprite` from `hibit_cast::GUN_POD` only to find its twin, and
  `sprites/retro8/bosses.rs:37` re-exports the hi-bit `REST`, `ACTIVE`
  and `BROKEN`. A sprite with no twin draws nothing, silently. Phase 3,
  the hi-bit removal, must re-key these first.
- The header at `game/draw/retro8/screens.rs:19-25` says the wall, map
  and plate draw "in their hi-bit colours". It is stale or misleading:
  they now draw master colours.

## Not measured

- Frame strips of motion. The `retro8_` sheet run was queued on the
  shared build lock and did not finish before this report.
- Flash rate. It is covered by the existing tests, not re-measured
  here.
- A real phone. The fresh-eyes agent pass (`skyfire-critique-evidence`
  4a) was not run.

## Human checks

1. A phone held upright in daylight, in a danger-10 fight. Is the RAY
   beam the first thing the eye goes to, before the pellets?
2. A sweeper crossing near the ship on a dim phone. Can the two be
   told apart at a glance?
3. A station scrolling by. Do the deck and ship shadows shimmer?
4. A large kill. Does it read as a fireball or as a grey ring?
5. Deuteranopia filter on a carrier wave. Are the gold carriers and
   the gold pods distinct enough to chase the right one?
