# Skyfire on PC screens: look enhancement plan, 2026-12-13

**Status (2026-12-13):**
- Items 2 to 5 shipped in PR #4. The sweeper became MINT, not FOREST:
  darker greens broke the 3:1 body rule or the deuteranopia hue rule.
- The user chose to build item 1, the cabinet layout, next and before
  the lane map (`ui/2026-12-13-lane-map-options.md`, Option A). It is
  built on branch `pc-cabinet`, with the layout picked at run time. The
  `--cabinet` flag and the `SKYFIRE_PC` switches described below are
  the prototype's and do not ship.

By `gfx-agent`. Exploration with prototypes, branch
`worktree-agent-a899c294c8787e9ad` (worktree
`.claude/worktrees/agent-a899c294c8787e9ad`). Nothing merged or pushed.
The user now targets desktop landscape windows first (judged at
1920 x 1080 and 1366 x 768, then 2560 x 1440), keyboard and mouse;
phones must keep working. The lane map / leg selection screen is
`ui-expert`'s and is left alone here.

Inputs: `reviews/2026-12-13-graphics-review.md` (my review of master),
`ui/2026-12-13-ui-audit.md` (landscape items), `display-whole-scale*.md`.
Images: `plans/claude/2026-12-13-pc-look-plan/` (below: `img/`).
Labels: **observed** (seen in a shot, or measured), **inferred**
(from code or numbers).

## What a desktop player sees today

**Observed** (`img/before-1080-sky-d10.png`, `-hull-outpost`,
`-boss-core`). Skyfire draws the sideways phone layout: a 560 x 336
canvas, the 240 x 320 field at (160, 8). At 1920 x 1080 it shows at a
whole 3x (1680 x 1008), with 120 px black bars left and right.

- **The right third is phone furniture.** ACTIVE and BOMB are
  144 x 100 touch plates (432 x 300 device px at 3x), mostly empty
  black. PAUSE and the sound button are thumb targets too. On a
  keyboard none of them is pressed. Their keys (E, B, P, M) are shown
  nowhere in play.
- **Every panel is the same white and blue double line**, the field's
  frame included. It reads as a form, not as a machine, and the field
  has no more weight than the SCORE box.
- **The field is already as tall as a whole scale allows.** At 1080 the
  field is 960 px tall: 3x is the ceiling (1080 / 320 = 3.375). A
  bigger field at 1080 would need a fractional scale. The 16 px ship is
  48 device px.
- **1366 x 768 is not crisp today.** The whole 2x box keeps 0.77 of the
  fitted area, under `WHOLE_SHARE` (0.83). So the display takes the
  sharp bilinear path at 2.29x, with a blended seam in every art pixel
  (inferred from `display::shown`).
- **At 3x and 4x the craft problems are plain.** The LANCE beam is the
  brightest, widest thing on the field. The hit flash barely shows on
  dark enemies. The deck and ship shadows' checker is fixed to the
  screen and boils as things move.

### Whole-number scaling, by canvas (computed with the `display::shown` rule)

| Screen | 560 x 336 (today) | 640 x 360 | **640 x 336** |
| --- | --- | --- | --- |
| 1920 x 1080 full | 3x, 82 % used | 3x, 100 % | **3x, 93 %** |
| 1920 x 1017 maximised window | 3x, 87 % | sharp 2.83x | **3x, 99 %** |
| 1366 x 768 full | sharp 2.29x | 2x, 88 % | **2x, 82 %** |
| 1366 x 705 maximised window | 2x, 78 % | sharp 1.96x | **2x, 89 %** |
| 2560 x 1440 full | 4x, 82 % | 4x, 100 % | **4x, 93 %** |
| 2560 x 1377 maximised window | 4x, 85 % | sharp 3.83x | **4x, 98 %** |
| 1280 x 720 | 2x | 2x | **2x** |
| 3840 x 2160 | 6x | 6x | **6x** |

640 x 336 is whole on every screen in the table, maximised windows
included, and keeps the field at its largest whole size everywhere
except 1366 x 768. There the field goes from 731 px (blurred seams) to
640 px (crisp): a trade to agree with the user. 640 x 360 fills a
1080p screen exactly, but falls to the sharp path in any maximised
window, so it is rejected.

## Ranked plan

Cost: S under a day, M one to three days, L a week or more.
Risk to the retro8 rules: master palette, one grid, no blends.

### 1. A desktop cabinet layout: 640 x 336, bezel and consoles (PROTOTYPED)

**What.**
- A third layout, `game::desktop()`, for landscape windows with a
  keyboard or mouse. It has a 640 x 336 canvas, with the field at
  (200, 8) in an 8 px stepped bezel (DIM, NIGHT, DUSK, lit from the top
  left, with eight bolts).
- A console plate on each side: flat DUSK, with a NIGHT lip on the top
  and left, a BLACK foot and corner rivets.
- The stat boxes become BLACK wells sunk into the plate (a SPACE shadow
  above, a NIGHT lip below), with their names engraved above in SILVER.
- A 3 px stripe of the sky's mood colour runs down each console's
  outer edge, so the cabinet warms with the danger.
- The right console holds the logo, the sound and PAUSE wells, ACTIVE
  and BOMB wells with key caps (E, B, P, M), and an engraved key
  legend.
- Prototype: `game/draw/retro8/cabinet.rs`, `game::desktop()`. Run it
  with `cargo run -p skyfire -- --cabinet`.

**Why it matters on PC.**
- The window is whole on every common desktop size (table above).
- The touch furniture gives way to the PC's own cues: key caps.
- The field gets a frame that ranks it above the HUD.
- The side space becomes era-style cabinet art instead of black bars.

**Evidence** (observed): `img/before-1080-sky-d10.png` against
`img/after-1080-sky-d10.png`, and the same for `-hull-outpost` and
`-boss-core`; `img/desktop-other-screens.png` (hangar, pause, game
over, boss in the cabinet).
- Contrast: SILVER labels on DUSK are 9.6:1, WHITE on the GUNMETAL key
  caps 5.1:1.
- 820 skyfire tests pass with the prototype; clippy is clean on native
  and wasm32.

**Not done in the prototype.**
- The hangar is the sideways one moved 40 px, and its wall stops short
  (`desktop-other-screens.png`, top). It needs a desktop layout of its
  own (`ui-expert`).
- Choosing the layout at run time (`frontend`): desktop for a
  landscape window with a fine pointer or keyboard, sized at least
  1280 x 672 CSS or physical px; phones keep the current layouts. In
  the browser, use `matchMedia('(pointer: fine)')` and the window size.
- The bezel is not redrawn over a shaken field's overhang.

**Cost:** M (layout, cabinet art, hangar and panels, layout choice,
tests: `check_one_grid`, `check_still` with the consoles as HUD, text
contrast).
**Risk, retro8:** none. Master colours only, scale-1 art, text at 1
and 2, no blends. **Risk, phone:** none if only desktop windows pick
it. The HUD restyle is shared with `ui-expert`: agree before shipping.

### 2. A calmer LANCE beam (PROTOTYPED)

**What.**
- The beam's body becomes NAVY, its outer two columns a half checker
  counted from the beam's own corner.
- Its SKY core is a quarter of its width, throbbing by one column, with
  a 1 px white line.
- Same width, same hit area. Prototype in `Game::draw_actives`.

**Why on PC.** At 3x the old beam was a 36 px column of SKY and WHITE:
the brightest mass on a 1080p screen, ahead of the pellets. Threats
must be brightest.

**Evidence** (observed).
- `img/cmp-lance.png` (4x, before and after): bright columns go from 8
  of 12 to 3 of 12.
- `img/cmp-grey-d10.png` (greyscale, danger 12): the beam is a thin
  line, and the pellet on it reads.
- Still open: the score pop-up `15` draws under the beam. Draw pop-ups
  and pods after the actives.

**Cost:** S. **Risk:** none (master colours, the dither rides with the
beam). Phone: same gain.

### 3. Ship apart from hazards in value (PROTOTYPED)

**What.**
- The sweeper becomes `[SLATE, FOREST, LEAF]` and the waller
  `[SLATE, FOREST, LIME]`: a FOREST mid, and a cool shade that shifts
  hue too.
- The prototype is a draw-time swap (`cast.rs::valued`). To ship it,
  change the constants and add `kit.rs` with `palette::grey_pairs()`.

**Why on PC.** A big screen does not fix value: a glance at the
periphery of a 27-inch screen reads value, not hue.

**Evidence.**
- Ship SILVER against the body mid (WCAG): LEAF 1.03 -> FOREST 3.00,
  and GREEN 1.41 -> FOREST 3.00 (computed).
- FOREST stays 3.5:1 on SPACE.
- `img/cmp-grey-sweeper.png` (4x greyscale, observed).

**Cost:** S. **Risk:** none. Phone: same gain.

### 4. A strong hit flash (PROTOTYPED)

**What.** An enemy's first 2 of `FLASH_STEPS` (4) draw as a WHITE
silhouette in its black keyline, and the last 2 a step lighter
(`master::flash`). Prototype in `retro8/cast.rs::draw_enemy`.

**Why on PC.** At 3x, hits on MAROON, SLATE and FOREST bodies were a
barely-visible tint. The white frame is the era's hit read, and it
shows from the far side of a desk.

**Evidence:** `img/cmp-flash.png` (observed; master's flash step on the
left, the white step on the right).

**Cost:** S. Bosses and parts need the same treatment (`Layers::draw_white`).
**Risk:** WHITE is the pellets' core colour, but only for 2 steps, and
its shape and keyline differ. Count it in the flash strip (3 a second
limit applies to screen flashes, not to sprite flashes). Phone: same
gain.

### 5. World-locked dither for shadows and the nebula (PROTOTYPED)

**What.**
- Deck shadows are counted from their tile, actor shadows from the
  actor's corner (`paint::dither_at`).
- The nebula is counted from its middle row, and its lean is taken
  from its own rows (`dy`), not the screen's (`y`).
- One test changes on purpose:
  `the_shadow_is_a_checker_fixed_to_the_field` now asserts that the
  checker rides with the ship (principle 4).

**Why on PC.** At 3x to 4x a crawling 2 x 2 checker is a visible boil
of 6 to 8 px cells.

**Evidence** (measured).
- A station scrolling one step at a time, the frames aligned by the
  deck's move.
- On each step the deck moved 1 px, 3,575 field pixels changed before
  and 2,034 after: 43 % less boil.
- `img/cmp-deck-dither.png` shows the strip.

**Cost:** S. **Risk:** none. It is principle 4 itself. Phone: same gain.

### 6. The large blast as a fireball, not a grey ring

**What.**
- Hold one or two frames of a GOLD and CREAM core.
- Break the outline with billows.
- Shade the smoke from GUNMETAL to NIGHT, lit from the top left.
- Hand-redraw `BLAST_L` frames 2 to 6 (32 x 32).

**Why on PC.** At 3x the big blast is 96 px across: its flat GREY
disc in a scarlet ring is the largest flat shape on screen (observed in
the review, `crop-blasts-4x.png`).

**Cost:** M (8 frames, hand placed). **Risk:** none. The fire's GOLD
and CREAM are the pickups' colours, so keep the core under 4 frames.

### 7. Background depth: a far parallax layer and mood

**What.**
- A fourth backdrop layer, slower than the far stars (0.04 px a step):
  distant megastructure silhouettes or dust lanes.
- Its colours are one step over the sky band, under the deck ceiling.
- Tie the cabinet's mood stripe to the same colour.

**Why on PC.** At 1080 the field is 720 x 960 px of mostly flat bands.
More visible area wants more depth cues than a phone does.

**Cost:** M. **Risk:** the backdrop ceiling and `check_stand_out` 3:1
must hold. Phone: none.

### 8. Station decks with large forms

**What.**
- Fewer, larger tiles: 16 to 32 px bulkheads and girders, lit lips, one
  window light per bay.
- Choose tiles by a seeded hash, so the 8 px grid stops repeating.
- Cool the refinery's plates away from the darts' reds.

**Why on PC.** At 3x the decks read as graph paper (observed,
`img/after-1080-hull-outpost.png`).

**Cost:** L. **Risk:** decks stay at or under WINE (3:1 for every
threat).

### 9. Boss silhouettes of their own

**What.** One signature feature per kind: the carrier's hangar mouth,
the lancer's long prow, the core's open ring. Hit boxes stay as they
are. Needs `game-designer`.

**Why on PC.** A 60 px boss is 180 px tall at 1080 and alone at the
top of a 960 px field (`img/after-1080-boss-core.png`). A shared
wedge-and-sockets shape shows.

**Cost:** L. **Risk:** tile rules (`bosses_are_tiles`).

### 10. Scanlines as a desktop option (frontend)

**What.** At 3x and up, a dark row every third device row, off by
default. The `Game::scanlines` setting exists; this is a display-side
treatment, not canvas art.

**Why on PC.** The era's look on a monitor; meaningless on a phone.

**Cost:** S to M (`frontend`). **Risk:** none to the canvas rules.
Judge it by eye.

## Recommended first batch

Items 2, 3, 4 and 5: all S, all prototyped, all helping phones as much
as PCs, with no rule risk. Then item 1 as an M, once `ui-expert` agrees
the HUD wells and key caps, `frontend` takes the layout choice, and the
hangar gets its desktop layout. Item 6 next.

## Records to update for PC-first

- **Done in this branch:** `skyfire-pixel-art` principle 2 says to judge
  at 1920 x 1080 and 1366 x 768 first.
- **Still to change:** `skyfire-critique-evidence` step 4 ("phone
  size") and its `evidence.sh` summary, which measure text and targets
  on a 390 x 844 phone only. They need a desktop row (CSS px at 3x and
  2x).
- The UI audit's sideways numbers (8.1 CSS px text) are phone-only. On
  a 1080p desktop, scale-1 capitals are 21 device px.

## Prototype files (branch only)

- `game.rs`: `DESKTOP_SIZE`, `desktop()`.
- `game/hub.rs`: `shifted_hangar`.
- `main.rs`: `--cabinet`.
- `game/draw/retro8/cabinet.rs`: new.
- `game/draw.rs`: the cabinet hooks and the LANCE.
- `game/draw/retro8/{cast,field,deck,backdrop}.rs`: the flash, the
  value swap and the dither.
- `game/draw/retro8.rs`: `proto()`. `SKYFIRE_NOPROTO=1` draws master's
  art for before shots.
- `game/tests/pc_look.rs`: flash and scroll shots.
- `SKYFIRE_PC=1` makes the `screenshots` test draw desktop and
  sideways.

The env switches are for prototyping only and go before any merge.

## Human checks

1. At 1920 x 1080, full screen and in a maximised window: does the
   cabinet read as one machine, and does the field still win the eye?
2. At 1366 x 768: is the crisp 2x field (640 px tall) better than
   today's larger, seamed 2.29x one?
3. A danger-10 fight with the LANCE on: do pellets now read first?
4. A station scrolling at 3x: do the shadows still shimmer?
