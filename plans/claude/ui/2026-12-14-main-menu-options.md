# Skyfire: main menu options, PC first (2026-12-14)

**Decision (user, 2026-12-14):** option C, the launch board; a click
on a run card flies at once (hover previews, as on the route chart);
phones keep today's wall, only the desktop cabinet changes. Built on
branch `main-menu-launch-board` (section 9). The card words are the
`game-designer`'s (section 9), not the first draft's in section 4.

Status: built (section 9). The mock-ups of options A and B stay as the
record of the choice; option C's are replaced by the game's own frames
(`built-*.png`).
Author: `ui-expert`. Base: `master` a1dbc58 (the cabinet layout and the
route chart shipped). Scope: the hangar as the desktop shows it
(`game/hub.rs` `desktop_hangar`, `game/hangar.rs`, `game/draw/wall.rs`;
spec `skyfire-hangar.md`): the wall of bays, the mode chip, the launch
rail and the six station panels.

Target: a browser window on a desktop, landscape, keys and mouse,
judged at 1920 x 1080 and 1366 x 768. Phones keep working and are not
the constraint.

Images are in `plans/claude/ui/2026-12-14-main-menu-options/`. Each
shot is the 640 x 336 cabinet canvas as the display shows it: a whole
3x centred in 1920 x 1080 (`*-1080.png`), a whole 2x centred in
1366 x 768 (`*-768.png`). `now-*` are the game's own frames (a scratch
test over `hub::{early, veteran_pilot, opened}`, the same states as the
`screenshots` set). `a-*`, `b-*` and `c-*` are mock-ups drawn by a
throwaway test-only module with the game's own wall, door, logo, font,
icons, pods, fighter and palette. They are rough: spacing, some words
and a few clips are not final. The module is not in the repo.

Tags: **observed** (seen in a shot, or read in the code's behaviour) or
**inferred** (worked out, not seen or felt).

## 1. Sizes on a desktop

| Window | Scale | Scale-1 cap | Scale-2 cap | Scale-3 |
|---|---|---|---|---|
| 1920 x 1080 | 3, whole | 21 px | 42 px | 63 px |
| 1366 x 768 | 2, whole | 14 px | 28 px | 42 px |
| 2560 x 1440 | 4, whole | 28 px | 56 px | 84 px |

As on the route chart, **size is not the problem** (inferred from the
cabinet's whole scales): scale-1 text is 14 px at worst, and the
smallest bay (202 x 66) is 404 x 132 device px at 1366. The problems are
how the screen is organised and how the mouse and keys reach it.

## 2. The menu today, for a mouse-and-keyboard player

Shots: `now-first-1080.png` (first launch), `now-early-1080.png` and
`now-early-768.png` (four runs in), `now-veteran-1080.png` (212 runs,
HEAT 3), `now-resume-1080.png` (a run saved), `now-panels.png` (SETUP,
LOG, DAILY, the seed entry, ASSIST, the saved-run wall; 1.5x of 1x).

### What works (keep it)

- **One key to fly** (observed): Space or Enter on the wall launches at
  the mode shown; the focus starts on LAUNCH. One click on the rail
  band does the same.
- **First launch is clear** (observed, `now-first-1080.png`): one
  BRIEFING board, the chip, LAUNCH and the call. Nothing else is a
  target.
- **The goal line** (observed): one gold goal under the door,
  `CHAIN 60 / YOU 41 OF 60`, is the right thing to read first.
- **Progression shows on the wall** (observed): shut bays carry their
  condition and a pip count (`ZONE 1-D / AT NORMAL`, 3 of 4); NEW tags;
  the heat beacons on the lintel; win chevrons on the deck. The light-up
  (shutter rises, sign blinks on, chime) plays once per part.
- **Saved runs are safe** (observed): RESUME under the right hand, NEW
  RUN beside it, a dropped save needs SURE.
- **It looks like Skyfire** (observed): the riveted wall, the star door,
  the fighter on its deck. The cabinet's bezel style carries over.

### What does not work

Ranked by cost to a desktop player.

1. **The mouse gets no answer before it clicks** (observed in code:
   `hub.rs:567`, "The hangar has no hover look"). Pointing at a bay
   changes nothing; a click opens it. The route chart, one screen later,
   answers hover with a gold cursor and a NEXT strip. The two screens
   teach two mouse models.
2. **The ways to fly are scattered** (observed). NORMAL and the heats
   are a chip in the bottom left whose `< >` are the only hint that
   Left/Right change it; DAILY is a bay that opens a panel with its own
   FLY TODAY; a seeded run is SETUP, then the SEED row, then an
   eight-wheel entry; ASSIST is SETUP's second page. A player who wants
   "today's route" or "the code a friend sent" must know which box hides
   it. Steps from the wall, counted from the code:

   | Goal | Keys | Mouse |
   |---|---|---|
   | Fly the mode shown | 1 (Space) | 1 |
   | Change mode | Left/Right on LAUNCH (not shown) | click a chip half |
   | Fly DAILY | 3 (Up, Fire, Fire) | 2 |
   | Fly a code | about 6 + typing (Up, Right, Fire, Down x n, Fire, type, Enter) | 3 + typing |
   | Turn ASSIST on | about 5 | 3 |
   | See a mode's splits | 4 | 3 |

3. **Key hints are missing where they matter** (observed). The wall
   says `CLICK LAUNCH OR SPACE` whatever the last input was; arrows, the
   bay grid and mode keys are never shown; the panels say `ESC: BACK`
   only. The seed entry's key line is scale 1 and dim
   (`TYPE IT, OR ARROWS TO TURN  ENTER: FLY`). The cabinet's own key
   caps (E, B, P, M in play) are not used on the menu.
4. **The bays say little for their size** (observed). Six 202 x 66 bays
   hold one value each (`RUNS 4`, `1-C`, `SOUND ON`); ARMORY holds three
   pods and no words. SETUP takes a sixth of the wall to say
   `SOUND ON`. Records (MEDALS, LOG, CHART) sit at the centre of the
   screen, where the decision to fly should be; the principle "record
   lowest, at the edges" is reversed.
5. **Panels are a separate screen, half empty** (observed,
   `now-panels.png`). Each panel replaces the whole wall; SETUP, LOG
   and DAILY fill under half of their 612 x 222 content; LOG shows `-`
   for most modes. DAILY's route preview is 16 px icons, and a node
   icon is drawn over `BEST TODAY` (the audit's P6, still there on the
   desktop).
6. **The wide canvas is used as a stretched phone** (observed). The
   desktop wall is the sideways phone wall widened 80 px
   (`desktop_hangar`'s doc says so). The chip floats in an empty bottom
   left; the BEST under it is the mode's best only.
7. **The goal speaks for one mode** (observed). The pinned goal and the
   BEST follow the chip; nothing on the wall compares modes (CADET
   NONE, HEAT 3 91400), and the splits a player chases are two panels
   deep.

## 3. What the menu must answer

From the hangar's rules (no core change for any option):

| Question | Source |
|---|---|
| How do I fly, and which ways are open | `Game::mode`, `progress.heat`, `rules::bay(Daily)`, seed entry |
| What is my goal now | `pinned_goal`, `also_goals` |
| My best, per way of flying | `log_rows`, `daily_today`, `best_splits` |
| What is new | `rules::unseen`, `Light::New`, the light-up queue |
| What is shut and how it opens | `Light::Shut { why, mark }` |
| A run saved | `resume_offer`, `resume_mode` |
| Records | MEDALS, LOG, ARMORY, CHART panels |
| Settings | sound, music, scanlines, full screen, ASSIST |

## 4. Options

All three share, so they are not repeated below:

- **Hover previews, a click acts**, as on the route chart: `Event::Hover`
  (already forwarded by `main.rs`) moves the cursor on the menu; the
  cursor is a steady 2 px gold rim (no blink).
- **Words for the input in use** (`Game::input_for`, `click_words`, as
  the chart): keys `ARROWS: PICK  SPACE: FLY`, mouse `POINT TO SEE,
  CLICK TO FLY`, touch `TAP ...`.
- **Key caps** in the cabinet style (`cabinet::key_cap`) on everything
  that has a key.
- The light-up, NEW tags, shut shutters with conditions and pips, the
  heat beacons, win chevrons and the BRIEFING board stay. The unlock
  ladder (`hangar.rs`) is not touched.
- The DAILY overlap (P6) is fixed whichever option is chosen.
- Phones keep today's wall unless said otherwise.

### A. Refit the wall

`a-mouse-vet-1080.png`, `a-mouse-shut-1080.png`, `a-keys-early-768.png`.

    +-------------------------------------------------------------+
    | [FULL]          ##[  SKYFIRE  ]##                   [SOUND]  |
    |               DAILY: ONE ROUTE A DAY          <- hover text  |
    |            BEST 48210  3 TRIES  9H LEFT                      |
    | [1 MEDALS     ] [2 LOG        ] [3 ARMORY     ]              |
    | [4 CHART      ] #5 DAILY  NEW # [6 SETUP      ]  <- gold rim |
    |  [<]      [>]  ///////////////////////////////////////////// |
    | [< HEAT 3 >]  |        /^\           [ LAUNCH  SPACE ]       |
    |  BEST 91400   |      =deck=        CLICK A BAY OR LAUNCH     |
    +-------------------------------------------------------------+

- Same wall, same panels. A bay under the pointer (or the keys' focus)
  gets the gold rim, and the goal's two lines say what it holds or how
  it opens (the shut-bay caption, shown on hover instead of after a
  click: `DAILY: SHUT / ZONE 1-D AT NORMAL  YOU 3 OF 4`).
- Number keys 1 to 6 open the bays; key caps on bays, chip and LAUNCH;
  the call follows the input.
- **Keys**: as today, plus 1 to 6. **Mouse**: hover reads, click opens
  or launches. Fly: 1 key or click. DAILY: 2 keys (5, Space) or 2
  clicks. Code: unchanged.
- Keeps: everything. Fixes items 1 and 3; leaves 2, 4, 5, 6 and 7.
- Cost: **S**, 1 to 2 days. Hover on the hangar (`hangar_act`),
  caption-on-hover through `caption()`, digit keys, key caps, the call
  through `input_for`, tests for hover and keys.

### B. Console menu: a list and its page

`b-keys-early-1080.png`, `b-keys-early-768.png`, `b-mouse-vet-1080.png`.

    +-------------------------------------------------------------+
    |    SKYFIRE        +-FLY--------------------------------------+|
    | +---------------+ |[CADET][NORMAL][HEAT1][HEAT2][HEAT3]     ||
    | |#FLY        1 #| | [<] MODE [>]                            ||
    | | DAILY  shut   | | > CHAIN 60                              ||
    | | CODE       3  | |   YOU 41 OF 60                          ||
    | | LOG        4  | | BEST AT NORMAL     ZONE SPLITS ||||||   ||
    | | MEDALS     5  | | 12300                                   ||
    | | ARMORY NEW 6  | | ALSO  NORMAL: ZONE 1-D                  ||
    | | CHART  NEW 7  | |       REACH ZONE 2-A        /^\         ||
    | | SETUP      8  | |                       [ LAUNCH  SPACE ] ||
    | +---------------+ | UP DOWN: MENU  SPACE: LAUNCH            ||
    | [SOUND M][FULL F] +-----------------------------------------+|
    +-------------------------------------------------------------+

- The classic home-console menu: eight rows down the left (FLY, DAILY,
  CODE, LOG, MEDALS, ARMORY, CHART, SETUP), the picked row's page on the
  right, always on screen. Panels stop being separate screens: each
  becomes a page in a 416 x 320 box.
- FLY's page holds the modes as tabs, the goal, the best and its zone
  splits, the next goals and LAUNCH. DAILY and CODE get pages of their
  own with their own fly plate.
- **Keys**: Up/Down (or 1 to 8) pick a row and its page shows at once;
  Right or Enter goes into the page, Esc back to the list; Space flies
  from FLY. **Mouse**: hovering a row marks it, a **click** shows its
  page (hover does not swap the page: the pointer crossing rows on its
  way to LAUNCH would flicker it); click the fly plate. Fly: 1 key or
  click. DAILY: 2 (2, Space) or 2 clicks. Code: 3 + typing.
- Keeps: ladder, light-up (rows light instead of bays), NEW tags,
  shut rows with their condition. Loses: the wall picture as the menu
  (only the logo and the riveted backdrop stay), the door and the
  fighter's rail as a place.
- Reads: the most familiar menu shape; everything one click away; good
  room for every page. But it is a form, not a hangar; the list
  dominates the eye, and the first thing seen is eight words, not "fly".
  On a first launch the list would show seven shut rows (or be hidden,
  which makes it a different screen).
- Cost: **L**, 4 to 6 days. New layout and focus model (list and
  page), every panel refitted to a narrower page, first-launch rules
  rethought, most of `tests/hub.rs` rewritten.

### C. Launch board: the ways to fly as cards (recommended)

As built: `built-hangar-early-1080.png`, `built-hangar-early-768.png`,
`built-hangar-full-1080.png`, `built-board-hover-daily-1080.png`,
`built-hangar-first-1080.png`, `built-board-resume-1080.png` (the mock-up
the user chose from was drawn in the same places; section 9 lists what
changed).

    +-------------------------------------------------------------+
    | +PILOT---------+  ##[  SKYFIRE  ]##  [SOUND  M] [FULL  F]   |
    | | RUNS 212     |                                            |
    | | WINS 12  8/8 |                                            |
    | +------+ +------+ #======# +------+ +------+               |
    | |  >   | |  >   | # (!)  # | cal  | | K7Q  |               |
    | |CADET | |NORMAL| #<HEAT3>#| DAILY| | CODE |               |
    | |BEST  | |BEST  | # BEST  #| BEST | | BEST |               |
    | |NONE  | |12300 | # 91400 #| 48210| | NONE |               |
    | |kind  | |12 zon| # more  #| today| | type |               |
    | +------+ +------+ #======# +------+ +------+               |
    | +HEAT 3------------------------------+ ////////////////     |
    | | > BEAT YOUR BEST      YOUR BEST,   |       /^\            |
    | |   AT HEAT 3           ZONE BY ZONE |   [ FLY   SPACE ]    |
    | |  ARROWS: PICK  SPACE: FLY          |                      |
    | +------------------------------------+                      |
    | [LOG   1] [MEDALS 2] [ARMORY 3] [CHART 4] [SETUP 5]          |
    +-------------------------------------------------------------+

- The screen answers "how do I fly" first. Five run cards across the
  middle, 118 x 132 each, in the route chart's card style: CADET,
  NORMAL, HEAT (one card; Left/Right or its arrows pick heat 1 to 3,
  pips show which), DAILY, CODE. Each card: icon, name at scale 2, its
  own best at scale 2, two lines on what it is. A shut card is
  shuttered with its condition (`WIN AT / NORMAL`, `ZONE 1-D / AT
  NORMAL`) and lights up when earned, exactly as a bay does today.
- Under the cards, the BRIEF strip shows the card under the cursor in
  full: its goal (the pinned goal of that mode, today's tries and hours
  for DAILY), your best zone by zone, the help line in the input's
  words. Beside it the launch bay: the fighter on its deck and the FLY
  plate (`LAUNCH` on a first launch). A run saved turns the bay into
  RESUME (gold, `ZONE 3, ONE SHIP`) with NEW RUN above, as today.
- The records go to the foot as five tabs with key caps 1 to 5 (LOG,
  MEDALS, ARMORY, CHART, SETUP), NEW tags and SHUT marks; each opens
  today's panel, unchanged. The pilot's record (runs, wins, medals)
  sits left of the door, SOUND and FULL SCREEN with key caps right of
  it.
- **Keys**: Left/Right pick a card (Up/Down on HEAT pick the heat,
  Down goes to the tabs), Space or Enter flies the card; 1 to 5 open
  the records; M sound, F full screen. **Mouse**: hovering a card moves
  the cursor and the BRIEF follows; a click on a card flies it (the
  chart's model), a click on FLY flies the card under the cursor; CODE
  opens the seed entry in the BRIEF strip's place. Fly: 1 key or 1
  click. DAILY: 2 keys (Right x n, Space) or 1 click. Code: 1 click +
  typing + Enter.
- **First launch** (`built-hangar-first-1080.png`): CADET and NORMAL lit, NORMAL
  under the cursor; HEAT, DAILY and CODE shut with their conditions (a
  first sight of what is to come, but they take no click); the BRIEF
  strip is the BRIEFING board; no tabs yet. Space or a click on
  NORMAL or LAUNCH flies. Unlike today, a click on empty wall does
  nothing but nudge: with cards on screen, "any click starts" would
  start the card the pointer is not on.
- Keeps: the wall, the door and its beacons, the fighter on the deck,
  the ladder, light-up, NEW tags, shutters and pips, every panel. DAILY
  and the seed entry move out of their bays into cards (DAILY's panel
  content becomes its BRIEF; the entry's wheels show in the BRIEF strip).
  ASSIST stays in SETUP.
- Reads: the decision to fly is the biggest thing on the screen, the
  records are the smallest (rank: act, progress, record). Every mode's
  best is visible at once, so a player compares without stepping a
  chip. It looks and works like the route chart: cards, a gold cursor,
  a strip that explains the card under it, one click goes.
- Risk: the CADET card is visible to a veteran (it is today, as a chip
  stop); a misclick on a card starts a run (mitigated: hover shows what
  will happen first, and the first second of a run can be backed out
  with Esc today only by ending the run, see decision 2).
- Cost: **M**, 3 to 4 days in the game crate. A cabinet-only layout
  (`desktop_hangar` becomes the board's rects), a `Focus` of cards and
  tabs, hover, card and BRIEF drawing (the chart's `frame` style),
  DAILY and CODE as cards, tests rewritten for the cabinet (rects, no
  overlap, every card's text fits, hover then click, keys, light-up on
  cards, first launch, saved run). Phones keep the wall, so the
  hangar's rules gain a second view (decision 3).

## 5. Comparison

| | Today | A refit | B list + page | C launch board |
|---|---|---|---|---|
| Hover answers | no | yes | rows mark, click shows | yes, BRIEF follows |
| Ways to fly on the first screen | 1 + chip | 1 + chip | FLY page modes | all 5 cards |
| Clicks to fly DAILY | 2 | 2 | 2 | 1 |
| Keys to fly a code | ~6 + typing | ~6 + typing | 3 + typing | 2 to 5 + typing |
| Every mode's best visible | no | no | on FLY page, one at a time | yes |
| Key hints | Space only | caps, input words | caps, input words | caps, input words |
| Records rank | centre of screen | centre | half the list | foot tabs |
| Matches the route chart | no | partly | no | yes |
| Hangar picture kept | yes | yes | logo only | yes |
| Panels | full screens | full screens | inline pages | full screens (DAILY, CODE inline) |
| Cost | - | S, 1-2 days | L, 4-6 days | M, 3-4 days |

## 6. Recommendation: C, the launch board

- The menu's one job on a PC is to start the run the player wants, and
  C makes all five ways to start visible, comparable and one click or
  one key away. Today two of them are buried in bays and panels.
- It is the route chart's grammar (cards, gold cursor, an explaining
  strip, hover previews and one click goes), so the two screens a
  player meets every run teach one mouse model.
- It keeps the hangar's identity and its whole progression system: the
  cards and tabs light up, shutter and tag exactly as bays do.
- B is the more familiar shape but costs twice as much, turns the hangar
  into a form and puts records level with flying. A is a good
  stop-gap: if C is too much now, A's hover, key caps and input words
  carry straight into C.

Decisions for the user:
1. A, B or C.
2. A click on a run card: **flies at once** (recommended, as the route
   chart; hover has already said what it will do), or selects it and
   FLY flies (one more click every run).
3. Phones: keep today's wall on phones (recommended; the board is drawn
   for the 640 px cabinet) or port C to the sideways and upright phone
   layouts later.

## 7. Build plan for C (if chosen)

Who builds: `ui-expert`, game crate only. `game-designer` confirms the
card words (`SLOWER, KIND`, `WIN: NEXT HEAT`). No core change.
`frontend` is not needed (hover and the last input exist).

Commits, test first:
1. Hover on the hangar: `Event::Hover` over a bay moves `hub.focus`
   (no act), in all layouts. Test: hover then click opens that bay;
   hover over nothing keeps the focus.
2. Calls and key caps by input (`input_for`): the wall's call and the
   panels' help. Test: `check_prompts` for keys, mouse and touch on the
   hangar screens.
3. `hub::desktop_board()` rects: cards, BRIEF, launch bay, tabs, pilot,
   sound, full. Tests: inside the canvas, no overlaps, every target at
   least 44 px at 2x, 8 px gaps.
4. Cabinet `Focus` of cards and tabs; keys (arrows, 1 to 5, Space) and
   mouse (hover, click flies). Tests: every way to fly from keys and
   from clicks; a shut card nudges and never flies; a saved run still
   asks SURE before a card drops it.
5. Draw the board: cards (lit, cursor, shut, lighting, NEW), BRIEF per
   card, launch bay and RESUME, tabs. Tests: `check_text` (scale 1 or
   2, 4.5:1, no overlap) on every board screen, `check_one_grid`, every
   card's name and best said, the light-up plays on a card and on a
   tab, first launch shows BRIEFING and no tabs.
6. DAILY's and the seed entry's content in the BRIEF strip; the DAILY
   overlap fixed. Tests: the entry types and flies from the CODE card;
   no text over an icon on the DAILY brief.
7. Screenshots `hangar-*` in the cabinet before and after, at 1x,
   1920 x 1080 and 1366 x 768.

## 8. Human checks (at most five)

1. At 1920 x 1080, a newcomer looks at the menu for 5 seconds: can they
   say how to fly today's route and what HEAT is?
2. Mouse: does "point to see, click to fly" on a card feel safe, or do
   runs start by accident?
3. Keys only: can a player reach the seed entry, type a friend's code
   and fly without a mouse, without help?
4. A veteran: is every mode's best on screen at once useful, or noise?
5. At 1366 x 768 windowed: is the card's scale-1 line comfortable?

## 9. Built (2026-12-14)

Branch `main-menu-launch-board`, game crate only, no core change.

What the desktop shows (`hub::desktop_hangar`, `draw/wall/board.rs`):

- Run cards CADET, NORMAL, HEAT, DAILY, CODE (118 x 132), the cursor a
  steady doubled gold rim. The words, from the `game-designer` check:

  | Card | Lines | Shut |
  |---|---|---|
  | CADET | SLOW, SHIELDED / SHORT: 2 ZONES | never |
  | NORMAL | ENDLESS ZONES / WIN: 2 ZONES | never |
  | HEAT n | HARDER RULES / MORE POINTS | CLEAR ZONE 2 / AT NORMAL (no heat open) |
  | DAILY | TODAY'S ROUTE / SHORT: 2 ZONES | ZONE 1-D / AT NORMAL, pips |
  | CODE | TYPE A CODE / FLY ITS ROUTE, best NONE KEPT | never |

  Both shut conditions are scale 1 on the shutter (14 px at 1366,
  21 px at 1080); their brief says them at scale 2.
- The brief under the card: the pinned goal (CADET keeps CLEAR CADET /
  2 LOSS MAX), NORMAL adds CLEAR ZONE 2 TO WIN, THEN BANK OR DIVE, HEAT 1
  and 2 add WIN TO OPEN HEAT n+1, DAILY says BEAT TODAY'S BEST / n TRIES,
  nH LEFT, CODE says FLY A CODE'S ROUTE / AT <mode> PACE (a code flies at
  the mode last picked, as `mode()` does today) and KEEPS NO BEST; with
  ASSIST on, ASSIST: NO UNLOCKS. The best zone by zone on its right. The
  help line in the input's words: POINT TO SEE, CLICK TO FLY / ARROWS:
  PICK  SPACE: FLY / TAP A CARD TO FLY; with a run saved SPACE: RESUME
  UP: NEW RUN or CLICK RESUME, OR A CARD; DROP SAVED RUN? and COSTS A
  SHIP as before.
- The launch bay: the fighter on its deck (win marks) and LAUNCH (dim
  while the cursor's card is shut); with a run saved NEW RUN over
  RESUME / ZONE n.
- Tabs LOG, MEDALS, ARMORY, CHART, SETUP with key caps 1 to 5, NEW tags,
  SHUT, the bays' light-up (shutter, sign, rim flash). They open
  today's panels, unchanged. PILOT, SOUND (M) and FULL SCREEN (F) along
  the top.
- First launch: the BRIEFING in the brief's place, no tabs, CLICK OR
  PRESS SPACE; as on the wall, a click on anything but a shut card
  flies (NORMAL under the cursor).

Input (`hub.rs`: `board_key`, `board_hover`, `board_press`):

- Pointer: hover moves the cursor (a mode card picks its mode, so the
  goal and best follow), a tab or a plate takes the focus; a click on a
  card flies it, on a shut card nudges and the brief says how it opens;
  the HEAT card's arrows step the heat; CODE opens the seed entry. A
  click during the light-up skips it and still acts on a card or plate,
  never a tab.
- Keys: Left/Right move along the cards, Up/Down step the heat on HEAT,
  Down goes to the tab under the card, Up back; 1 to 5 open the tabs
  (`main.rs` sends digits as `Key::Type`); Space, Enter or P fly the
  card, or RESUME with a run saved; Up to NEW RUN then Fire twice drops
  the save. Esc on the cards quits on the desktop as before.

Kept: the unlock ladder, the light-up order and its once-only rule,
NEW tags, the saved-run guard (DROP SAVED RUN? on a card's click), the
panels, the game over plates.

Not done here: the DAILY panel's route icon still overlaps BEST TODAY
(the panel was not touched, so phone screens stay byte for byte the
same); DAILY's route depending on unlocks and a DAILY clear counting as
a win are the coordinator's to raise.

Evidence:

- Phone screens unchanged: the `screenshots` set before (master) and
  after, 864 landscape and portrait PPMs (retro and hi-bit), 0 differ
  (`cmp`). `phone-*.png` are four of them at 2x.
- Desktop: 24 screens per look differ, all hangar or ready screens;
  `built-*.png` are frames from the `screenshots` test (new
  `board-*` shots), at 3x in 1920 x 1080 and 2x in 1366 x 768.
- Tests: `game/tests/board.rs` (targets inside, 4 px apart, at least 22
  canvas px = 44 device px at 2x; hover previews and never flies; a
  click flies each open card; shut cards never fly and say how they
  open; keys over cards and tabs, 1 to 5; the HEAT card's heat by keys
  and arrows; a saved run resumes on Space and a card asks first; first
  launch; light-up; the brief's words by card and input). Wall tests
  that are about the chip, the rail band or the bay grid now run on
  the two phone layouts only.
