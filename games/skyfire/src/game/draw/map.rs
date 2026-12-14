//! The lane map's state and the gate (round fifteen,
//! `plans/claude/ui/skyfire-round15.md`): which stops are flown, a
//! choice, ahead or cut, how each link is drawn (the route chart draws
//! them: `draw::chart`); the gate's boons, then BANK and DIVE with the
//! stakes in words. Places are in `game::lanes`.

use super::*;
use crate::game::lanes::{
    self, BOON_CALL_Y, FRACTURE_CALL_Y, FRACTURE_MUL_Y, GATE_NOTE_Y, GATE_TITLE_Y, HELP_Y,
    NEXT_RUNG_Y, RUNG_Y, STAKES_Y, TOOK_Y, on_canvas,
};
use skyfire_core::Tint;
use skyfire_core::route::{LANES, MIDDLE, Node, ZONE_LEGS};
use skyfire_core::zone::Rung;

/// How a link between two nodes is drawn: by width as well as colour,
/// so the plan reads without colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// Flown or no longer reachable: 1 px, dusk.
    Off,
    /// Reachable from here: 2 px, silver.
    Open,
    /// From the cursor's plate (and to it): 3 px, gold.
    Lit,
    /// Flown: 2 px, slate.
    Flown,
}

impl Link {
    /// Its width (px) and colour.
    pub fn look(self) -> (i32, Rgb) {
        match self {
            Link::Off => (1, master::DUSK),
            Link::Open => (2, master::SILVER),
            Link::Lit => (3, GOLD),
            Link::Flown => (2, master::SLATE),
        }
    }
}

/// How a node is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Flown: a dusk frame, its icon slate.
    Flown,
    /// The next leg's: a plate, the touch target.
    Choice,
    /// Reachable later: a small frame, its icon in colour.
    Ahead,
    /// No path from here reaches it: a small frame, its icon dusk.
    Cut,
}

/// The chart's help line by the input in use: a finger, a mouse (hover
/// shows a stop in NEXT, a click flies it), or keys (the arrows walk
/// the choices, fire flies the one shown); upright the shorter forms.
pub const MAP_HELP: &str = "TAP A STOP TO GO";
pub const MAP_MOUSE: &str = "POINT TO SEE, CLICK TO GO";
pub const MAP_MOUSE_TALL: &str = "CLICK A STOP TO GO";
pub const MAP_KEYS: &str = "ARROWS: PICK  FIRE: GO";
pub const MAP_KEYS_TALL: &str = "ARROWS, FIRE: GO";

/// What a beacon holds, where a stop's hint is asked for.
pub const BEACON_HINT: &str = "CHAMPION";
/// What the beacon pays, in the help's place at the map's foot while a
/// beacon is a choice (led by the champion mark), at 1.5x: one more pod,
/// and the boss's scrap and its NO-HIT prize twice over
/// (`CHAMPION_PODS`, `CHAMPION_PAY`). One line: the foot has no room
/// for a second under the cursor's stop (round seventeen, 2.7).
pub const BEACON_REWARD: &str = "+1 POD  X2 SCRAP/NO-HIT";
/// The px between the champion mark and the words it leads.
pub const BEACON_MARK_GAP: i32 = 3;
/// Under the beacon leg's title: flying it lights the beacon.
pub const BEACON_LIT_LINE: &str = "CHAMPION AHEAD";

/// What the map shows of a champion zone boss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Champion {
    /// A beacon can still be flown: the mark and the word dim.
    May,
    /// The beacon is lit, or the cursor is on it: bright.
    Will,
}
/// The gate's words.
pub const TAKE_ONE: &str = "TAKE ONE";
pub const RUNG_NOTE: &str = "BANK BONUS X2 HERE";
pub const STAKES: [&str; 3] = [
    "DIE AFTER A DIVE:",
    "THIS BONUS IS LOST",
    "YOUR SCORE IS KEPT",
];
pub const BANK_WORDS: [&str; 2] = ["BANK", "RUN ENDS"];
pub const DIVE_WORDS: [&str; 2] = ["DIVE", "DEEPER"];
/// The DIVE card's foot from `FRACTURE_GATE` (gate 3): diving takes a
/// fracture card.
pub const DIVE_FRACTURE: &str = "FRACTURE";
/// Over the next zone's boss on the DIVE card.
pub const DIVE_BOSS: &str = "BOSS";
/// The DIVE card's champion row (2.6): px between the mark and the
/// tint's name, and between the name and `BOSS`.
pub const DIVE_MARK_GAP: i32 = 3;
pub const DIVE_WORD_GAP: i32 = 4;
/// The fracture step's call, and its way back.
pub const FRACTURE_CALL: &str = "A FRACTURE TO DIVE";
pub const BACK_WORDS: &str = "BACK TO BANK";
pub const GATE_HELP: &str = "TAP OR FIRE";

impl Game {
    /// What each node of the zone's map is now, by leg (A first) and
    /// lane: flown, a choice, ahead or cut off. `None` where the map has
    /// no node.
    pub fn stops(&self) -> [[Option<Stop>; LANES]; ZONE_LEGS as usize] {
        let field = &self.field;
        let map = &field.map;
        let at = field.zone_leg();
        let mut out = [[None; LANES]; ZONE_LEGS as usize];
        // What can still be reached: the choices, then what they lead to.
        let mut reach = [[false; LANES]; ZONE_LEGS as usize];
        if (at as usize) <= reach.len() {
            reach[at as usize - 1][field.lane.min(LANES - 1)] = true;
        }
        for leg in at..ZONE_LEGS {
            for lane in 0..LANES {
                if reach[leg as usize - 1][lane] {
                    for (to, _) in map.next(leg, lane) {
                        reach[leg as usize][to] = true;
                    }
                }
            }
        }
        for (k, column) in map.nodes.iter().enumerate() {
            let leg = k as u32 + 1;
            for lane in 0..LANES {
                if column[lane].is_none() {
                    continue;
                }
                out[k][lane] = Some(match leg {
                    l if l < at => {
                        if self.flown_lane(l) == Some(lane) {
                            Stop::Flown
                        } else {
                            Stop::Cut
                        }
                    }
                    l if l == at => {
                        if lane == field.lane {
                            Stop::Flown
                        } else {
                            Stop::Cut
                        }
                    }
                    l if l == at + 1 && reach[k][lane] && l < ZONE_LEGS => Stop::Choice,
                    _ if reach[k][lane] => Stop::Ahead,
                    _ => Stop::Cut,
                });
            }
        }
        out
    }

    /// The lane flown at leg `leg` (before the one in play): A and D
    /// stand in the middle; B is known while C is being picked (the lane
    /// in play), else from the lane in play's links back.
    fn flown_lane(&self, leg: u32) -> Option<usize> {
        let field = &self.field;
        match leg {
            1 | ZONE_LEGS => Some(MIDDLE),
            l if l == field.zone_leg() => Some(field.lane),
            _ => None,
        }
    }

    /// How the link from `leg`'s `from` lane to the next leg's `to` is
    /// drawn, given the stops and the cursor's choice lane.
    pub fn link(
        &self,
        leg: u32,
        from: usize,
        to: usize,
        stops: &[[Option<Stop>; LANES]],
        cursor: Option<usize>,
    ) -> Link {
        let at = self.field.zone_leg();
        let k = leg as usize - 1;
        let (a, b) = (stops[k][from], stops.get(k + 1).and_then(|s| s[to]));
        match (a, b) {
            (Some(Stop::Flown), Some(Stop::Flown)) => Link::Flown,
            (Some(Stop::Flown), Some(Stop::Choice)) if leg == at => {
                if cursor == Some(to) {
                    Link::Lit
                } else {
                    Link::Open
                }
            }
            (Some(Stop::Choice), Some(Stop::Ahead)) if cursor == Some(from) => Link::Lit,
            (Some(Stop::Choice | Stop::Ahead), Some(Stop::Ahead)) => Link::Open,
            _ => Link::Off,
        }
    }

    /// The tint the map's champion marks wear: the lit beacon's, or the
    /// one this zone's beacon would light.
    pub fn map_tint(&self) -> Option<Tint> {
        self.champion_tint().or_else(|| self.field.zone_beacon())
    }

    /// The lane of the beacon on offer as a choice now, if one is.
    #[cfg(test)]
    pub fn beacon_choice(&self) -> Option<usize> {
        self.field
            .choices()
            .into_iter()
            .find_map(|(lane, node)| (node == Node::Beacon).then_some(lane))
    }

    /// What the map shows over the zone boss: a champion that will come
    /// (the beacon lit, or the cursor on a beacon plate), one that may (a
    /// beacon still ahead), or none.
    pub fn map_champion(
        &self,
        stops: &[[Option<Stop>; LANES]],
        cursor: Option<usize>,
    ) -> Option<Champion> {
        if self.beacon_lit() {
            return Some(Champion::Will);
        }
        let map = &self.field.map;
        let mut may = false;
        for (k, row) in stops.iter().enumerate() {
            for (lane, stop) in row.iter().enumerate() {
                if map.node(k as u32 + 1, lane) != Some(Node::Beacon) {
                    continue;
                }
                match stop {
                    Some(Stop::Choice) if cursor == Some(lane) => return Some(Champion::Will),
                    Some(Stop::Choice | Stop::Ahead) => may = true,
                    _ => {}
                }
            }
        }
        may.then_some(Champion::May)
    }

    /// The choice under the keyboard cursor: its lane.
    pub fn cursor_lane(&self) -> Option<usize> {
        let choices = self.field.choices();
        choices
            .get(self.route_cursor.min(choices.len().saturating_sub(1)))
            .map(|&(lane, _)| lane)
    }

    /// The gate (`Leg::Gate`): the boon first, then BANK or DIVE.
    pub(super) fn draw_gate(&self, canvas: &mut Canvas, layout: &Layout) {
        let Some(gate) = self.at_gate() else {
            return;
        };
        let (fx, fy) = layout.field;
        let middle = fx + 120;
        draw_box(canvas, on_canvas(lanes::panel(), layout), None);
        let number = gate.number;
        centered(
            canvas,
            &format!("GATE {number}"),
            (middle, fy + GATE_TITLE_Y),
            GOLD,
            2,
        );
        // The note row holds one line (round seventeen phase 2): the
        // rung's note while BANK is on the cards, else a zone boss's
        // escape, else the rung's note while the boons wait.
        let escape = self.gate_escape();
        let fracture = self.fracture_step();
        let cards = gate.boon.is_some() && !fracture;
        match gate.rung {
            Some(rung) => {
                let name = rung.label();
                let size = if pixelfont::text_size(&name, 3).0 <= 220 {
                    3
                } else {
                    2
                };
                title(canvas, &name, (middle, fy + RUNG_Y), master::ORCHID, size);
            }
            None => {
                let (_, rung) = Rung::next_from(number + 1);
                let text = format!("{} NEXT", rung.label());
                let size = fit(&text, 220, Small::Overflow);
                centered(canvas, &text, (middle, fy + RUNG_Y), master::ORCHID, size);
            }
        }
        let note = (middle, fy + GATE_NOTE_Y);
        match (gate.rung.is_some(), escape) {
            (true, _) if cards => {
                centered(canvas, RUNG_NOTE, note, GOLD, 2);
            }
            (_, Some(escape)) => draw_gate_escape(canvas, note, escape),
            // The note is about BANK, which the fracture step puts
            // behind BACK: the step's call takes its room.
            (true, None) if !fracture => {
                centered(canvas, RUNG_NOTE, note, GOLD, 2);
            }
            _ => {}
        }
        let Some(boon) = gate.boon else {
            // Step 1: three boons, one to take.
            for (i, boon) in gate.boons.iter().enumerate() {
                let rect = on_canvas(lanes::boon_row(i), layout);
                draw_box(canvas, rect, None);
                if i == self.gate_cursor {
                    canvas.outline(rect, GOLD, 2);
                }
                let (x, y) = center(rect);
                centered(canvas, boon.name(), (x, y - 8), GOLD, 2);
                let about = boon.about();
                let size = fit(about, rect.w - 8, Small::Overflow);
                centered(canvas, about, (x, y + 9), WHITE, size);
            }
            centered(canvas, TAKE_ONE, (middle, fy + BOON_CALL_Y), WHITE, 2);
            centered(
                canvas,
                &super::retro8::cabinet::call(GATE_HELP),
                (middle, fy + HELP_Y),
                DIM,
                2,
            );
            return;
        };
        if self.fracture_step() {
            return self.draw_fracture_step(canvas, layout);
        }
        // Step 2: BANK or DIVE.
        let took = format!("TOOK {}", boon.name());
        centered(canvas, &took, (middle, fy + TOOK_Y), GREEN, 2);
        let armed = self.gate_armed();
        for (i, lines) in self.choice_lines().into_iter().enumerate() {
            let rect = on_canvas(lanes::choice_card(i), layout);
            draw_box(canvas, rect, None);
            if armed && i == self.gate_cursor {
                canvas.outline(rect, GOLD, 2);
            }
            let (x, _) = center(rect);
            for (text, y, color, why) in lines {
                if i == 1
                    && text == DIVE_BOSS
                    && let Some(tint) = self.field.next_zone_beacon()
                {
                    let at = (x, rect.y + y);
                    self.draw_dive_champion(canvas, at, tint, armed, layout.field_rect());
                    continue;
                }
                let color = if armed { color } else { DIM };
                // A small word stays small; a value goes small only
                // when too wide.
                let size = match why {
                    Small::Label => Size::Small(why),
                    _ => fit(&text, rect.w - 8, why),
                };
                centered(canvas, &text, (x, rect.y + y), color, size);
            }
        }
        for (i, line) in STAKES.iter().enumerate() {
            let color = if i < 2 { master::SALMON } else { WHITE };
            centered(canvas, line, (middle, fy + STAKES_Y[i]), color, 2);
        }
        // How far the next rung is, where banking pays double.
        let (legs, rung) = legs_to_rung(number + 1, 1);
        let text = legs_line(legs, rung);
        let size = fit(&text, lanes::PANEL.2 - 12, Small::MapNode);
        centered(
            canvas,
            &text,
            (middle, fy + NEXT_RUNG_Y),
            master::ORCHID,
            size,
        );
        centered(
            canvas,
            &super::retro8::cabinet::call(GATE_HELP),
            (middle, fy + HELP_Y),
            DIM,
            2,
        );
    }

    /// The zone boss's escape this gate stands behind, as its share in
    /// tenths and its pay: the run screen's last boss end, when it got
    /// away. A gate comes only after its zone's boss, so the last end
    /// is that boss's.
    pub fn gate_escape(&self) -> Option<(u8, u64)> {
        self.at_gate()?;
        let (end, _) = self.boss_ends.last()?;
        end.escaped.then_some((end.share_tenths, end.points))
    }

    /// The DIVE card's boss row when the next zone offers a beacon
    /// (2.6): the champion mark, the tint its champion would wear and
    /// `BOSS`, centred on `at` (canvas px); dim until the cards arm.
    fn draw_dive_champion(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        tint: Tint,
        armed: bool,
        area: Rect,
    ) {
        let (mw, mh) = plate::MARK_SIZE;
        let (tw, th) = pixelfont::text_size(tint.name(), 1);
        let (bw, _) = pixelfont::text_size(DIVE_BOSS, 1);
        let left = at.0 - (mw + DIVE_MARK_GAP + tw + DIVE_WORD_GAP + bw) / 2;
        let top = at.1 - th / 2;
        plate::draw_champion_mark(canvas, (left, at.1 - mh / 2), (Some(tint), 1, !armed), area);
        let (name, word) = if armed {
            (plate::mark_inks_on(canvas, Some(tint)).1, DIM)
        } else {
            (DIM, DIM)
        };
        let x = left + mw + DIVE_MARK_GAP;
        label(canvas, tint.name(), (x, top), name, Small::Label);
        let x = x + tw + DIVE_WORD_GAP;
        label(canvas, DIVE_BOSS, (x, top), word, Small::Label);
    }

    /// The lines of the BANK and DIVE cards: text, its centre's row in
    /// the card, its colour when armed, and why it may go small. DIVE
    /// names the next zone, the multiplier it brings (with the fracture
    /// it takes from gate 3) and the next zone's boss (its `BOSS` row
    /// led by the champion mark and tint when its beacon is offered:
    /// [`Game::draw_dive_champion`]).
    pub fn choice_lines(&self) -> [Vec<(String, i32, Rgb, Small)>; 2] {
        let zone = self.field.zone() + 1;
        let fractured = !self.fracture_offer().is_empty();
        let (_, boss) = self.field.next_zone_boss();
        let foot = if fractured {
            (DIVE_FRACTURE, master::SALMON)
        } else {
            (DIVE_WORDS[1], WHITE)
        };
        let o = Small::Overflow;
        [
            vec![
                (BANK_WORDS[0].to_string(), 18, GOLD, o),
                (format!("+{}", self.field.bank_bonus()), 46, WHITE, o),
                ("NOW".to_string(), 70, WHITE, o),
                (BANK_WORDS[1].to_string(), 98, WHITE, o),
            ],
            vec![
                (DIVE_WORDS[0].to_string(), 15, master::SKY, o),
                (format!("ZONE {zone}"), 35, WHITE, o),
                (self.field.dive_label(fractured), 55, GREEN, o),
                (DIVE_BOSS.to_string(), 72, DIM, Small::Label),
                (boss.to_string(), 87, master::ORCHID, Small::MapNode),
                (foot.0.to_string(), 105, foot.1, o),
            ],
        ]
    }

    /// The gate's third step (from gate 3, after DIVE): the fracture
    /// cards, each its sigil and the rank it comes at, its name and what
    /// it does; the multiplier now and with it; BACK to BANK and DIVE.
    fn draw_fracture_step(&self, canvas: &mut Canvas, layout: &Layout) {
        let (fx, fy) = layout.field;
        let middle = fx + 120;
        let area = layout.field_rect();
        let armed = self.gate_armed();
        let row = self.fracture_row();
        centered(
            canvas,
            FRACTURE_CALL,
            (middle, fy + FRACTURE_CALL_Y),
            master::SALMON,
            2,
        );
        let cards = self.fracture_offer();
        // One size for every card's line, so the cards read alike.
        let sigil = FRACTURE_MARK * CARD_SIGIL_SCALE;
        let width = lanes::FRACTURE_CARD.2 - (sigil + 24);
        let all_fit = cards.iter().all(|&f| {
            let about = f.about(self.fracture_rank_next(f));
            pixelfont::text_size(about, 2).0 <= width
        });
        let about_size = if all_fit {
            Size::Scale(2)
        } else {
            Size::Small(Small::MapNode)
        };
        for (i, &fracture) in cards.iter().enumerate() {
            let rect = on_canvas(lanes::fracture_card(i), layout);
            draw_box(canvas, rect, None);
            if armed && row == i {
                canvas.outline(rect, GOLD, 2);
            }
            let rank = self.fracture_rank_next(fracture);
            let at = (rect.x + 8, rect.y + 7);
            // The sigil's own pips show the rank it comes at.
            draw_fracture_sigil(canvas, fracture, rank, at, CARD_SIGIL_SCALE, area);
            let (head, plain) = if armed { (GOLD, WHITE) } else { (DIM, DIM) };
            let left = rect.x + 8 + sigil + 8;
            label(canvas, fracture.name(), (left, rect.y + 9), head, 2);
            let right = rect.x + rect.w - 8;
            label_right(canvas, roman(rank), (right, rect.y + 9), plain, 2);
            let about = fracture.about(rank);
            let y = rect.y + if all_fit { 33 } else { 37 };
            label(canvas, about, (left, y), plain, about_size);
        }
        let mul = format!(
            "{} -> {}",
            self.field.multiplier_label(),
            self.field.dive_label(true)
        );
        let size = fit(&mul, lanes::PANEL.2 - 12, Small::MapNode);
        centered(canvas, &mul, (middle, fy + FRACTURE_MUL_Y), GREEN, size);
        let back = on_canvas(lanes::back_row(), layout);
        draw_box(canvas, back, None);
        if armed && row >= cards.len() {
            canvas.outline(back, GOLD, 2);
        }
        let color = if armed { WHITE } else { DIM };
        centered(canvas, BACK_WORDS, center(back), color, 2);
    }
}

/// Legs still to fly, from leg `leg` (1 is A, not yet cleared) of zone
/// `zone`, to the gate of the next rung, and that rung: at gate 4 (the
/// next zone's leg A) 8 to THE SEAM.
pub fn legs_to_rung(zone: u32, leg: u32) -> (u32, Rung) {
    let (gate, rung) = Rung::next_from(zone);
    let legs = (gate - zone.min(gate)) * ZONE_LEGS + (ZONE_LEGS + 1 - leg.clamp(1, ZONE_LEGS));
    (legs, rung)
}

/// The goal line: `8 LEGS TO THE SEAM`, `1 LEG TO OUTER DARK`.
pub fn legs_line(legs: u32, rung: Rung) -> String {
    let s = if legs == 1 { "" } else { "S" };
    format!("{legs} LEG{s} TO {}", rung.label())
}

/// The widest the gate's escape line may be (the panel's inside, as the
/// rung's name).
pub const GATE_ESCAPE_W: i32 = 220;
/// Between the escape's words and its pay, at scale 1 (doubled at 2).
pub const GATE_ESCAPE_GAP: i32 = 5;

/// A zone boss's escape on the gate's note row, centred on `at`:
/// `ESCAPED 70%` in salmon, then the pay in gold; scale 2, or small
/// when the pay is too long for the panel at 2 (read with no time
/// limit, as the map's stops).
fn draw_gate_escape(canvas: &mut Canvas, at: (i32, i32), (tenths, points): (u8, u64)) {
    let (words, pay) = plate::gate_escape_words(tenths, points);
    let width = |scale: i32| {
        pixelfont::text_size(&words, scale).0
            + GATE_ESCAPE_GAP * scale
            + pixelfont::text_size(&pay, scale).0
    };
    let size = if width(2) <= GATE_ESCAPE_W {
        Size::Scale(2)
    } else {
        Size::Small(Small::MapNode)
    };
    let scale = size.scale();
    let (_, h) = pixelfont::text_size(&words, scale);
    let left = at.0 - width(scale) / 2;
    let top = at.1 - h / 2;
    label(canvas, &words, (left, top), master::SALMON, size);
    let x = left + pixelfont::text_size(&words, scale).0 + GATE_ESCAPE_GAP * scale;
    label(canvas, &pay, (x, top), GOLD, size);
}
