# Skyfire: lane map options, PC first (2026-12-13)

**Decision (user, 2026-12-13):** Option A, the full-screen route chart,
with the mouse as "hover previews, one click goes". It is built after
the desktop cabinet layout (plan item 1 in `../2026-12-13-pc-look-plan.md`)
and inside it. The pod counts on the cards need `game-designer` to
confirm them first. The `lane_mock.rs` module named below was a
throwaway in the exploration's worktree; it is not in the repo.

Status: exploration; nothing built in the game, nothing committed.
Author: `ui-expert`. Base: `master` 76a3346. Scope: the screen between
legs where the player picks the next leg (`Leg::Route`,
`games/skyfire/src/game/draw/map.rs`, `game/lanes.rs`, core
`route::Map` / `Node`). The gate (BANK / DIVE) is only touched where
the audit's P5 items share code.

Target changed for this round: **desktop landscape windows first**
(1920 x 1080 and 1366 x 768, then 2560 x 1440), keyboard and mouse
primary. Phone and touch must keep working; they are not the constraint.

Images are in `plans/claude/ui/2026-12-13-lane-map-options/`. Desktop
shots are the 560 x 336 canvas as the display shows it: whole 3x
centred in 1920 x 1080 (`*-1080.png`), and the sharp path (nearest to 3x,
smoothed to 768 tall) in 1366 x 768 (`*-768.png`). `tall-compare.png`
is the portrait sanity check at 2x: today, A, B, C left to right. Map
seed 3989, zone 3 (three B nodes, a shop, a repair yard and a beacon),
the ship with 2 lives, no shield, 1 of 5 bombs, 37 scrap, FAN 3.
Mock-ups come from a test-only module,
`games/skyfire/src/game/draw/lane_mock.rs` (`lane_map_mockups`, writes
only with `SKYFIRE_SHOTS`); they use the game's own font, icons and
palette. They are rough: spacing and a few overlaps are not final.

Tags: **observed** (seen in a shot or measured) or **inferred** (worked
out from code or numbers).

## 1. How the current screen reads on a desktop

Shots: `now-wide-z3-a-1080.png`, `now-wide-z3-a-768.png`,
`now-wide-z1-a-1080.png`.

Display numbers for the 560 x 336 landscape canvas (inferred from
`display::shown`, `WHOLE_SHARE` 0.83):

| Screen | Scale | Path | Scale-1 cap | Scale-2 cap |
|---|---|---|---|---|
| 1920 x 1080 (full or windowed) | 3 | whole | 21 px | 42 px |
| 1366 x 768 full | 2.29 | sharp (2x keeps 0.77 of the box) | 16 px | 32 px |
| 1366 x 768 windowed (about 700 tall) | 2 | whole | 14 px | 28 px |
| 2560 x 1440 | 4 | whole | 28 px | 56 px |

So on a PC, **size is not the problem**: scale-1 text is 14 to 28 px
tall, above every floor in the evidence kit. The problems are what the
screen shows and how input works.

Diagnosis, ranked by cost to play:

1. **The route ahead is unnamed (P10)** - observed. Leg C nodes are
   24 px icons with no word: at 1080 the shop is a blue disc, the
   repair yard a green cross, the beacon a cone. A newcomer cannot tell
   a shop from a pod. The choice that matters (which B leads to the
   shop or repair) is the one the screen does not spell out.
2. **Mouse picks blind** - inferred from `Game::card_at` and
   `handle`. A left click on a plate commits at once; there is no hover
   state (Skyfire never reads `Pointers::hover`), so the foot only
   describes the keyboard cursor, not what the mouse is on. One stray
   click is a wrong leg with no undo.
3. **Prompts are for the wrong device (P3)** - observed. `TAP A LIT
   STOP` on a desktop with keys and mouse; Left/Right and Fire, which
   work, are never shown. `LastInput` and `widgets::Prompt` exist in
   `sandbox-ui`; Skyfire uses neither.
4. **Danger per plate is a scale-1 digit in a corner** - observed. At
   1080 it reads (21 px) but it is the smallest, least contrasted item
   on the plate; the big `DANGER 6` sits at the foot for the cursor
   only, so comparing three plates means moving the cursor three times.
5. **What a node gives is one word, for the cursor only** - observed.
   `PATROL / DANGER 6`; nothing says a HARD boss leaves a third pod, a
   nest rare ones, a repair yard a shield or bombs. The ship state that
   decides the pick (no shield, 1 of 5 bombs, 37 scrap against 25 to
   60 prices) is in the HUD boxes, away from the choice, and the gun is
   not shown at all.
6. **The map uses 37 % of the canvas** - observed (panel 232 x 302 of
   560 x 336). The side columns keep play HUD that means nothing while
   picking: CHAIN, the current leg's DANGER meter, an empty CARGO box,
   and ACTIVE and BOMB, two 144 x 100 touch buttons on a desktop.
7. **Blinks on their own rhythm** - inferred from code. The plate
   outline blinks off 1 in 4 beats of 12 steps (`map.rs:379`, the gate
   at `:524`, `:547`, `:670`), not `widgets::blink_on`; a still shot can
   catch the cursor off. The fracture payoff `SCORE X1.5 -> X2.62`
   falls to scale 1 because it is 226 px at scale 2 and the room is 220
   (`map.rs:714`).

What works and stays (observed): the zone reads bottom to top like the
flight; gold links from the cursor show what a pick opens; cut-off
nodes are dotted and dusk, so state reads without colour; plates are
large targets (192 x 156 device px at 1080).

## 2. What the screen must answer

Agreed with the core as it is (no core change needed for any option):

| Question | Source |
|---|---|
| Kind of each node, every leg | `Map::nodes`, `Node::name` |
| Danger of each fight node | `Field::shown_base_for(stage + k, node)` |
| What it gives | game-crate words per `Node` (see note) |
| What each choice leads to | `Map::next(leg, lane)` |
| Where docks are (shop, repair, treasure, derelict) | `Map::nodes`, `Game::stops` |
| Boss, its danger, champion or not | `Map::boss`, `map_champion` |
| Zone, gate, rung, multiplier | as today |
| Ship: lives, shield, bombs of max, scrap, gun and level | `Field::{lives, ship, bombs, stats.bombs_max, scrap}` |

Note: the pod counts in the reward words (`2 PODS`, `3 PODS`, `RARE
PODS`) are inferred from the `Node` docs; `game-designer` confirms them
before build.

## 3. Options

### A. Full-screen route chart

`a-wide-z3-a-keys-1080.png`, `a-wide-z3-b-mouse-1080.png`,
`a-wide-z3-a-keys-768.png`; portrait: `tall-compare.png`, second.

    +--------------------------------------------------------------+
    | ZONE 3                 GATE 3                          X1.5  |
    |  LEG A        LEG B            LEG C                         |
    |            +---------+      +---------+                      |
    |            |PATROL  6|======|SHOP  NO |\     +-----------+   |
    | +-------+ //|2 PODS   |     |BUY ITEMS| \    |  (skull)  |   |
    | |PATROL |=  +---------+     +---------+  >---| LANCER II |   |
    | | (ship)| \ |HARD    7|-----|BEACON  6|-/    | DANGER 7  |   |
    | +-------+  \|3 PODS   |  /  |CHAMPION |      | CHAMPION? |   |
    |             +---------+ /   +---------+      +-----------+   |
    |             |NEST    7|-----|REPAIR NO|                      |
    |             +---------+     +---------+                      |
    | +-SHIP-------------+ +-NEXT----------------------------+    |
    | | LIVES 2 SHIELD NONE| PATROL  A FIGHT       DANGER 6  |    |
    | | BOMBS 1/5 SCRAP 37 | BOSS LEAVES 2 PODS              |    |
    | | GUN FAN 3          | THEN SHOP OR BEACON             |    |
    | +------------------+ | ARROWS PICK   FIRE GO           |    |
    +--------------------------------------------------------------+

- The map takes the whole canvas while it is up (HUD, ACTIVE and BOMB
  hidden). Wide: legs left to right, lanes as rows. Tall: legs bottom
  to top as today, lanes as columns, on the whole 256 x 504 canvas.
- Every node is a 112 x 58 card: icon, name at scale 2, danger at
  scale 2 (or `NO FIGHT`), reward at scale 1. The cursor's card is gold
  and doubled; the boss is a tall card at the right.
- SHIP strip (lives, shield, bombs, scrap, gun) and NEXT strip (the
  cursor's node in full, what it leads to, the prompt for the input in
  use) under the chart.
- **Keys**: Up/Down (and Left/Right) move between the choices, which
  stack in one column; Fire or Start goes. 1 to 3 presses.
- **Mouse**: hovering a choice moves the cursor (NEXT follows); a click
  goes. 1 click, never blind.
- **Touch**: tap a lit card. Targets 112 x 58 canvas px: 130 x 67 CSS
  sideways on a phone; upright 78 x 60 cards are 119 x 91 CSS - above 44.
- Text: names and danger scale 2 (42 px at 1080, 32 at 768); rewards,
  labels scale 1 (21 / 16 px); upright phone 10.7 CSS for scale 1.
- Reads: every node of the zone carries kind, danger and reward at
  once, so the player compares lanes without moving the cursor. Most
  information, best use of a wide screen.
- Cost: highest. A new layout module (chart geometry for two
  orientations, hit rects, the hover path), a HUD-off rule for the map,
  about 500 lines and tests; 3 to 4 days. Risk: the map turns 90
  degrees between layouts (round fifteen rejected a sideways strip for
  "two maps to teach"); with the PC first, the wide chart is the one
  most players learn.

### B. Route cards, one per choice

`b-wide-z3-a-keys-1080.png`, `b-wide-z3-b-mouse-1080.png`; portrait:
`tall-compare.png`, third.

    +--------------------------------------------------------------+
    | ZONE 3                 GATE 3                          X1.5  |
    |                       PICK LEG B                             |
    | +[1]-------------+ +[2]-------------+ +[3]-------------+     |
    | |    (patrol)    | |    (hard)      | |    (nest)      |     |
    | |     PATROL     | |      HARD      | |      NEST      |     |
    | |    DANGER 6    | |    DANGER 7    | |    DANGER 7    |     |
    | | BOSS LEAVES 2  | | BOSS LEAVES 3  | |   RARE PODS    |     |
    | |------ THEN ----| |----- THEN -----| |----- THEN -----|     |
    | | (o) SHOP       | | (^) BEACON   6 | | (+) REPAIR     |     |
    | | (^) BEACON   6 | | (+) REPAIR     | |                |     |
    | +----------------+ +----------------+ +----------------+     |
    | (skull) EVERY LANE ENDS AT LANCER II  DANGER 7               |
    | LIVES 2  SHIELD NONE  BOMBS 1/5  SCRAP 37  GUN FAN 3          |
    |                ARROWS PICK   FIRE GO                         |
    +--------------------------------------------------------------+

- No graph: each choice is a card holding its whole lane (the leg big,
  then the leg after as rows, the boss in a shared strip). Ship state
  in one row.
- **Keys**: Left/Right then Fire, or a number key 1 to 3 to go at once
  (one press). **Mouse**: hover a card, click it; cards are 176 x 196
  canvas px (528 x 588 at 1080), the easiest target of the three.
  **Touch**: tap a card.
- Text: name, danger and the THEN rows at scale 2; one reward line at
  scale 1.
- Reads: the clearest "what does this pick give me" for leg B. But the
  zone's shape is gone (which C nodes two lanes share is told twice,
  not seen), and at leg C the cards are half empty, each saying `THEN
  LANCER II` (`b-wide-z3-b-mouse-1080.png`). Docks on lanes not chosen
  can only be read card by card.
- Cost: medium. A new screen of about 350 lines, simpler hit rects than
  A; reverses round fifteen's map. 2 to 3 days.

### C. Hybrid: the field map, named, with side panels

`c-wide-z3-a-mouse-1080.png`, `c-wide-z3-a-keys-768.png`,
`c-wide-z3-b-keys-1080.png`; portrait: `tall-compare.png`, fourth.

    +--SCORE--+ +------ field map (as today) ------+ +-NEXT LEG---+
    | 0       | |            GATE 3                | | (patrol)   |
    +-SHIP----+ |        (skull) LANCER II 7       | |  PATROL    |
    | LIVES  2| |   [o]        [^]6       [+]      | |  DANGER 6  |
    | SHIELD  | |   SHOP     BEACON     REPAIR     | |  A FIGHT   |
    |   NONE  | |  +------+ +------+ +------+      | | BOSS LEAVES|
    | BOMBS1/5| |  |PATROL| | HARD | | NEST |      | |   2 PODS   |
    | SCRAP 37| |  |     6| |     7| |     7|      | | THEN       |
    | GUN FAN3| |  +------+ +------+ +------+      | | (o) SHOP   |
    | AHEAD:  | |          (ship)                  | | (^) BEACON6|
    | SHOP C  | | ZONE 3                     X1.5  | | ARROWS     |
    | REPAIR C| |                                  | | FIRE TO GO |
    +---------+ +----------------------------------+ +------------+

- The map stays on the field, read bottom to top, same geometry in
  both layouts. Every node is named (scale 1 on a black plate so links
  never cross the word); each danger is scale 2 beside its node.
- Landscape: the left column becomes SHIP (ship state, plus a list of
  the docks still reachable and on which leg); the right column, where
  ACTIVE and BOMB sit, becomes NEXT LEG (the cursor's node in full, its
  reward, what it leads to, the prompt). Upright: the foot gains the
  reward line; ship state stays in the HUD as today.
- **Keys**: Left/Right then Fire, as today. **Mouse**: hover a plate,
  NEXT follows; a click goes. **Touch**: unchanged.
- Text: names scale 1 (21 / 16 px desktop, 10.7 / 8.1 CSS phone),
  dangers and NEXT scale 2.
- Reads: fixes P10, P3 and the blind click, one map in both layouts.
  Still small on a big screen: the map stays 37 % of the canvas, rewards
  for nodes other than the cursor's are not shown, and the eye moves
  between three columns.
- Cost: lowest. About 250 lines in `map.rs` and two panel rects in
  `lanes.rs`, a guard so ACTIVE and BOMB take no taps on the map; 1 to
  2 days.

### Shared by every option

- Prompts by the last input (`sandbox_ui::LastInput`): keys `ARROWS PICK
  FIRE GO`, mouse `POINT TO SEE  CLICK TO GO`, touch `TAP A LIT STOP`;
  `check_prompts` for keys and touch on the map screen.
- Hover: `main.rs` forwards `Pointers::hover` through `hover_moved` as a
  new `Event::Hover(pos)` (game crate only; `sandbox-ui` already has
  both); on the map a hover over a choice sets `route_cursor`.
- The cursor is steady (2 px gold, no blink): a choice must never look
  unselected. Any blink left on map or gate moves to
  `widgets::blink_on`.
- Fracture payoff: `X1.5 -> X2.62` (154 px) at scale 2, the word SCORE
  dropped (gate code, same file).
- No core change.

## 4. Comparison

| | Today | A chart | B cards | C hybrid |
|---|---|---|---|---|
| Nodes named | next leg | all | next + after | all |
| Danger per node | scale 1 | scale 2, all | scale 2, all | scale 2, all |
| Reward per node | cursor, 1 word | all | next leg, all | cursor |
| Zone shape visible | yes | yes | no | yes |
| Ship state at the choice | HUD, no gun | strip | strip | panel (wide) |
| Canvas used (wide) | 37 % | 98 % | 98 % | 37 % + panels |
| Mouse preview | no | hover | hover | hover |
| Keys to go | 1-3 | 1-3 | 1 (number) | 1-3 |
| Layouts teach one map | yes | turns 90 deg | yes (cards) | yes |
| Cost | - | 3-4 days | 2-3 days | 1-2 days |

## 5. Recommendation: A, the full-screen route chart

- The PC is now the target, and A is the only option that uses a wide
  screen for the decision: every node carries kind, danger and reward
  at once, so lanes are compared by eye, not by stepping a cursor.
  That is the job of a route screen.
- It keeps what works in today's map (the zone's shape, gold links
  from the cursor, dotted cut-offs) where B throws it away, and B's
  leg-C cards are mostly empty.
- The ship and the choice sit side by side (SHIP and NEXT strips): no
  shield next to a REPAIR card, 37 scrap next to a SHOP card.
- The play HUD and touch buttons, meaningless while picking, leave the
  screen.
- The 90-degree turn is the real cost. It is acceptable because the
  wide chart is what most players see; the tall chart is today's map
  given the whole canvas, so phone players lose nothing.

If the cost is too high now, build **C first** (1 to 2 days, fixes P3,
P10 and the blind click) and A later; the shared items above carry
over.

Decisions for the user:
1. A, B or C.
2. Mouse: click goes at once after hover (recommended), or click
   selects and a second click goes (safer, one more click every leg).

## 6. Build plan for A (if chosen)

Who builds: `ui-expert` (game crate only). `game-designer` confirms the
reward words. `frontend` is not needed (hover and `LastInput` exist).

Commits, test first:
1. `Event::Hover` from `Pointers::hover`; hover over a choice sets the
   cursor. Test: a hover over the second card moves `route_cursor`,
   a click there picks it.
2. Input-aware map prompt from `LastInput`. Test: `check_prompts` for
   keys and touch on the map.
3. `lanes::chart` geometry for wide and tall: card rects per leg and
   lane, boss card, SHIP and NEXT strips. Tests: every card inside the
   canvas in both layouts on zones 1 to 12 over a seed sweep, no two
   cards overlap, each card at least 44 CSS px on a 390 x 844 and an
   844 x 390 phone, links clear of card text.
4. Draw the chart; HUD and buttons off while `Leg::Route`. Tests:
   `check_text` (scale 1 or 2, contrast 4.5:1, no overlap) on map
   screens, `check_one_grid`, every node's name and danger said
   (`said` record) in both layouts, card text fits its card.
5. Steady cursor and `blink_on` for the gate; fracture payoff at
   scale 2. Tests: a strip of 60 steps shows the cursor on every step;
   the payoff is said at scale 2.
6. Screenshots `map-a`, `map-b`, `map-zone3` in both layouts and at
   desktop size, before and after.

## 7. Human checks (at most five)

1. At 1920 x 1080, a newcomer looks at the chart for 5 seconds: can
   they say where the shop is and how to get there?
2. At 1366 x 768 windowed: is the scale-1 reward line comfortable?
3. Mouse: does hover-to-preview then click feel safe, or do picks
   still happen by accident?
4. A phone held upright: are the 78 x 60 tall-chart cards easy to hit,
   and is the screen too busy?
5. After ten legs on A: does the turn between the wide chart and the
   flight upward confuse anyone?
