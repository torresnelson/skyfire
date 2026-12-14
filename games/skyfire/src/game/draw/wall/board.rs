//! The desktop's launch board (`plans/claude/ui/2026-12-14-main-menu-options.md`,
//! option C): the ways to fly as run cards across the middle (CADET,
//! NORMAL, HEAT, DAILY, CODE), the brief of the card under the cursor
//! and the launch bay under them, the records as tabs along the foot.
//! The wall, the door and its beacons, the deck and the fighter, the
//! light-up, NEW tags and shutters are the hangar's own; places are
//! `hub::desktop_hangar`'s, input `hub`'s board functions.

use super::*;
use crate::game::draw::retro8::cabinet;
use crate::game::hub::{Card, LaunchBoard, TABS};
use sandbox_ui::InputKind;
use skyfire_core::HEAT_LEVELS;

/// The goal's lines in the brief are centred this far from its left
/// edge: on its left part, the splits on its right.
pub const BRIEF_GOAL_X: i32 = 168;

/// What each card is, two lines under its best.
pub const CARD_LINES: [[&str; 2]; 5] = [
    ["SLOW, SHIELDED", "SHORT: 2 ZONES"],
    ["ENDLESS ZONES", "WIN: 2 ZONES"],
    ["HARDER RULES", "MORE POINTS"],
    ["TODAY'S ROUTE", "SHORT: 2 ZONES"],
    ["TYPE A CODE", "FLY ITS ROUTE"],
];
/// The brief's extra line for NORMAL.
pub const NORMAL_WIN: &str = "CLEAR ZONE 2 TO WIN, THEN BANK OR DIVE";
/// The brief's extra line with ASSIST on.
pub const ASSIST_LINE: &str = "ASSIST: NO UNLOCKS";
/// The brief's help lines, by the input in use.
pub const BOARD_KEYS: &str = "ARROWS: PICK  SPACE: FLY";
pub const BOARD_MOUSE: &str = "POINT TO SEE, CLICK TO FLY";
pub const BOARD_TOUCH: &str = "TAP A CARD TO FLY";
pub const SAVED_KEYS: &str = "SPACE: RESUME  UP: NEW RUN";
pub const SAVED_MOUSE: &str = "CLICK RESUME, OR A CARD";

impl Game {
    /// The launch board, the whole canvas.
    pub(super) fn draw_launch_board(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        board: &LaunchBoard,
    ) {
        let wall = &layout.hangar;
        let area = whole(layout);
        self.draw_wall(canvas, area);
        self.draw_door(canvas, wall, area);
        self.draw_pilot(canvas, board.pilot);
        self.draw_switches(canvas, wall);
        for i in 0..Card::ALL.len() {
            self.draw_run_card(canvas, layout, board, i);
        }
        if self.first_launch() {
            self.draw_board(canvas, wall, area);
            let colour = if self.nudged() {
                Some(GOLD)
            } else {
                self.call_color()
            };
            if let Some(colour) = colour {
                // The first launch's call, as the wall's, under the BRIEFING.
                let call = cabinet::call(CALL_FIRST);
                outlined(canvas, &call, (320, 317), colour, master::BLACK, 2, area);
            }
        } else {
            self.draw_brief(canvas, layout, board);
            for k in 0..TABS.len() {
                self.draw_tab(canvas, board, k);
            }
        }
        self.draw_launch_bay(canvas, layout, board);
    }

    /// A lamp's look now: how far its shutter is down (of 15), whether
    /// its sign is on and whether the rim flashes (the bays' light-up).
    fn lamp_look(&self, lamp: Lamp, lit: bool) -> (i32, bool, bool) {
        match self.lighting() {
            Some((now, age)) if now == lamp => (
                15 - age.min(15) as i32,
                sign_on(age),
                (23..30).contains(&age),
            ),
            _ if self.lamp_waiting(lamp) => (15, false, false),
            _ if lit => (0, true, false),
            _ => (15, false, false),
        }
    }

    /// The pilot's record: runs, wins, medals.
    fn draw_pilot(&self, canvas: &mut Canvas, rect: Rect) {
        draw_box(canvas, rect, Some("PILOT"));
        note_box(rect);
        let progress = &self.progress;
        if self.first_launch() {
            label(canvas, "NEW PILOT", (rect.x + 10, rect.y + 14), WHITE, 2);
            return;
        }
        let runs = format!("RUNS {}", progress.runs);
        label(canvas, &runs, (rect.x + 10, rect.y + 8), WHITE, 2);
        let more = format!(
            "WINS {}  MEDALS {}/{}",
            progress.wins,
            progress.medals.count_ones(),
            MEDALS.len()
        );
        let at = (rect.x + 10, rect.y + 27);
        label(canvas, &more, at, master::SILVER, Small::Status);
    }

    /// SOUND and FULL SCREEN, each with its key.
    fn draw_switches(&self, canvas: &mut Canvas, wall: &HangarLayout) {
        let mut switch = |rect: Rect, name: &str, state: (&str, Rgb), key: &str| {
            draw_box(canvas, rect, None);
            note_box(rect);
            label(canvas, name, (rect.x + 8, rect.y + 8), WHITE, 2);
            let (word, colour) = state;
            label(
                canvas,
                word,
                (rect.x + 8, rect.y + 27),
                colour,
                Small::Status,
            );
            cabinet::key_cap(canvas, Rect::new(rect.x, rect.y + 20, rect.w - 2, 20), key);
        };
        let sound = if self.sound_on {
            ("ON", GREEN)
        } else {
            ("OFF", master::SILVER)
        };
        switch(wall.sound, "SOUND", sound, "M");
        if self.fullscreen {
            switch(wall.full, "FULL", ("SCREEN", master::SILVER), "F");
        }
    }

    /// The heat the HEAT card shows.
    fn card_heat(&self) -> u32 {
        if !self.cadet && self.heat > 0 {
            self.heat
        } else {
            self.hub.heat.clamp(1, self.progress.heat.max(1))
        }
    }

    /// A run card's best: its mode's, today's for DAILY.
    fn card_best(&self, card: Card) -> Option<u64> {
        let name = match card {
            Card::Cadet => Mode::Cadet.name(),
            Card::Normal => Mode::Heat(0).name(),
            Card::Heat => Mode::Heat(self.card_heat()).name(),
            Card::Daily => return Some(self.daily_today().best),
            Card::Code => return None,
        };
        let rows = self.log_rows();
        Some(rows.iter().find(|r| r.name == name).map_or(0, |r| r.best))
    }

    /// Run card `i`: its icon, name, best and what it is; shut, its
    /// shutter and condition; the cursor's a doubled gold rim.
    fn draw_run_card(&self, canvas: &mut Canvas, layout: &Layout, board: &LaunchBoard, i: usize) {
        let area = whole(layout);
        let card = Card::ALL[i];
        let r = board.cards[i];
        let light = self.card_light(card);
        let shut = matches!(light, Light::Shut { .. });
        let lamp = Lamp::Bay(Station::Daily.index());
        let (down, lit, flash) = if card == Card::Daily {
            self.lamp_look(lamp, !shut)
        } else if shut {
            (15, false, false)
        } else {
            (0, true, false)
        };
        let cursor = i == self.board_card().index();
        canvas.fill_rect(Rect::new(r.x - 1, r.y - 1, r.w + 2, r.h + 2), master::BLACK);
        note_box(r);
        if cursor {
            canvas.outline(r, GOLD, 2);
        } else {
            canvas.outline(r, if lit { BOX_BLUE } else { master::DUSK }, 1);
        }
        let cx = r.x + r.w / 2;
        let iy = r.y + 22;
        match card {
            Card::Cadet | Card::Normal => {
                let flame = Some(((self.steps / 8 + i as u64) % 2) as usize);
                scene::fighter(canvas, (cx - 8, iy - 8), (1, None, flame), area);
            }
            Card::Heat => node_at(canvas, Node::Hard, (cx - 12, iy - 12), lit, area),
            Card::Daily if lit => {
                scene::art_centred(
                    canvas,
                    &DAILY_ICON,
                    (cx, iy),
                    &scene_ramps::DAILY_PAGE,
                    1,
                    area,
                );
            }
            Card::Daily => scene::silhouette(canvas, &DAILY_ICON, (cx - 8, iy - 8), (DIM, 1), area),
            Card::Code => {
                for k in 0..3 {
                    let well = Rect::new(cx - 22 + k * 15, iy - 8, 13, 16);
                    canvas.fill_rect(well, master::GUNMETAL);
                    canvas.fill_rect(Rect::new(well.x, well.y, well.w, 1), master::SILVER);
                }
            }
        }
        let heat_open = card == Card::Heat && !shut;
        let title = if heat_open {
            format!("HEAT {}", self.card_heat())
        } else {
            card.name().to_string()
        };
        let ink = match (lit, cursor) {
            (false, _) => DIM,
            (true, true) => GOLD,
            (true, false) => WHITE,
        };
        centered(canvas, &title, (cx, r.y + 50), ink, 2);
        if heat_open {
            if self.progress.heat > 1 {
                for (k, arrow) in ["<", ">"].into_iter().enumerate() {
                    centered(canvas, arrow, center(board.heat_arrows[k]), DIM, 2);
                }
            }
            let size = (8, 4);
            let w = pips_w(HEAT_LEVELS, size);
            pips(
                canvas,
                (cx - w / 2, r.y + 62),
                HEAT_LEVELS,
                self.card_heat(),
                master::RED,
                size,
            );
        }
        let lower = Rect::new(r.x + 2, r.y + 70, r.w - 4, r.h - 72);
        if lit {
            let best = match self.card_best(card) {
                None => "NONE KEPT".to_string(),
                Some(0) => "NONE".to_string(),
                Some(best) => best.to_string(),
            };
            label(canvas, "BEST", (r.x + 8, r.y + 74), DIM, Small::Label);
            label(canvas, &best, (r.x + 8, r.y + 84), WHITE, 2);
            for (k, line) in CARD_LINES[i].iter().enumerate() {
                let at = (r.x + 8, r.y + 106 + k as i32 * 11);
                label(canvas, line, at, master::SILVER, Small::MapNode);
            }
        }
        if down > 0 {
            let shutter = Rect::new(lower.x, lower.y, lower.w, lower.h * down / 15);
            fill(canvas, shutter, lower, master::NIGHT);
            let mut y = shutter.y + 3;
            while y < shutter.y + shutter.h {
                fill(
                    canvas,
                    Rect::new(shutter.x, y, shutter.w, 1),
                    lower,
                    master::DUSK,
                );
                y += 4;
            }
            if shutter.h >= 5 {
                let foot = Rect::new(shutter.x, shutter.y + shutter.h - 5, shutter.w, 5);
                fill(canvas, foot, lower, master::BLACK);
                hazard(canvas, foot, master::UMBER, 0, lower);
            }
        }
        if let (Light::Shut { why, mark }, 15) = (light, down) {
            let tapped = self
                .hub
                .shut_tap
                .is_some_and(|(at, step)| at == i && self.steps < step + MOAT_NUDGE_STEPS);
            let colour = if tapped { GOLD } else { master::SILVER };
            let mut y = lower.y + 12;
            for line in why {
                let w = pixelfont::text_size(line, 1).0;
                let back = Rect::new(cx - w / 2 - 3, y - 2, w + 6, 11);
                canvas.fill_rect(back, master::BLACK);
                note_box(back);
                centered(canvas, line, (cx, y + 3), colour, Small::Status);
                y += 14;
            }
            if let Some((have, need)) = mark {
                let pip = (7, 4);
                let w = pips_w(need, pip);
                let x = cx - w / 2;
                canvas.fill_rect(Rect::new(x - 2, y, w + 4, pip.1 + 2), master::BLACK);
                pips(canvas, (x, y + 1), need, have, master::SKY, pip);
            }
        }
        if flash {
            canvas.outline(Rect::new(r.x - 3, r.y - 3, r.w + 6, r.h + 6), WHITE, 1);
        }
        let lighting =
            matches!(self.lighting(), Some((now, _)) if now == lamp && card == Card::Daily);
        let blink_on = self.steps % NEW_PERIOD < NEW_PERIOD * 2 / 3;
        if light == Light::New && down == 0 && !lighting && blink_on {
            let (w, _) = tag_size(1);
            new_tag(canvas, (r.x + r.w - w - 5, r.y + 5), 1);
        }
    }

    /// The brief: the card under the cursor in full (its goal, how it
    /// is won, the best zone by zone), and the help line in the words of
    /// the input in use.
    fn draw_brief(&self, canvas: &mut Canvas, layout: &Layout, board: &LaunchBoard) {
        let area = whole(layout);
        let brief = board.brief;
        let card = self.board_card();
        let light = self.card_light(card);
        let shut = matches!(light, Light::Shut { .. });
        let title = match card {
            Card::Heat if !shut => format!("HEAT {}", self.card_heat()),
            _ => card.name().to_string(),
        };
        canvas.fill_rect(brief, master::BLACK);
        draw_box(canvas, brief, Some(&title));
        note_box(brief);
        let mode_card = matches!(card, Card::Cadet | Card::Normal | Card::Heat);
        let cx = brief.x + BRIEF_GOAL_X;
        let line = |canvas: &mut Canvas, text: &str, top: i32, colour: Rgb| {
            outlined(canvas, text, (cx, top + 7), colour, master::BLACK, 2, area);
        };
        let top = layout.hangar.goal_y;
        let told = self.dropped_save || self.caption().is_some();
        match light {
            _ if told => self.draw_goal(canvas, layout),
            Light::Shut { why, .. } => {
                line(canvas, &format!("TO OPEN {}:", card.name()), top, GOLD);
                line(canvas, &format!("{} {}", why[0], why[1]), top + 18, WHITE);
            }
            _ if card == Card::Daily => {
                let today = self.daily_today();
                let hours = rules::hours_left(self.clock_ms);
                line(canvas, "BEAT TODAY'S BEST", top, GOLD);
                let tries = format!("{} TRIES, {hours}H LEFT", today.tries);
                line(canvas, &tries, top + 18, WHITE);
            }
            _ if card == Card::Code => {
                line(canvas, "FLY A CODE'S ROUTE", top, GOLD);
                line(
                    canvas,
                    &format!("AT {} PACE", self.mode().name()),
                    top + 18,
                    WHITE,
                );
            }
            _ => self.draw_goal(canvas, layout),
        }
        let mut notes: Vec<&str> = Vec::new();
        let win = format!("WIN TO OPEN HEAT {}", self.card_heat() + 1);
        if !shut && !told {
            match card {
                Card::Normal => notes.push(NORMAL_WIN),
                Card::Heat if self.card_heat() < HEAT_LEVELS => notes.push(&win),
                Card::Code => notes.push("KEEPS NO BEST"),
                _ => {}
            }
            if self.assist != Assist::OFF && (mode_card || card == Card::Code) {
                notes.push(ASSIST_LINE);
            }
        }
        for (k, note) in notes.iter().enumerate() {
            let at = (cx, brief.y + 52 + k as i32 * 10);
            centered(canvas, note, at, master::SILVER, Small::MapNode);
        }
        if mode_card && !shut {
            let x = brief.x + 312;
            let head = (x, brief.y + 10);
            label(canvas, "BEST, ZONE BY ZONE", head, DIM, Small::Label);
            if self.best_splits.is_empty() {
                label(canvas, "NONE YET", (x, brief.y + 30), DIM, Small::Label);
            } else {
                self.draw_splits_bars(canvas, (x, brief.y + 24), 28);
            }
        }
        let saved = self.resume_offer();
        let input = self.input_for(layout);
        let asked = self.drop_asked().is_some();
        let (text, colour) = match (saved, input) {
            _ if asked => (DROP_ASK, master::RED),
            (Some((_, true)), _) => (RESUME_COST, GOLD),
            (Some(_), InputKind::Keys) => (SAVED_KEYS, WHITE),
            (Some(_), _) => (SAVED_MOUSE, WHITE),
            (None, InputKind::Keys) => (BOARD_KEYS, WHITE),
            (None, InputKind::Mouse) => (BOARD_MOUSE, WHITE),
            (None, InputKind::Touch) => (BOARD_TOUCH, WHITE),
        };
        let colour = if self.nudged() && !asked {
            GOLD
        } else {
            colour
        };
        let at = (brief.x + brief.w / 2, layout.hangar.call.1);
        outlined(canvas, text, at, colour, master::BLACK, 2, area);
    }

    /// The mode's best, zone by zone: a bar a zone (up to eight), its
    /// height the score at the zone's end.
    fn draw_splits_bars(&self, canvas: &mut Canvas, (x, y): (i32, i32), h: i32) {
        let splits = &self.best_splits;
        let shown = &splits[..splits.len().min(8)];
        let top = shown.iter().copied().max().unwrap_or(1).max(1);
        for (i, &split) in shown.iter().enumerate() {
            let bx = x + i as i32 * 14;
            canvas.fill_rect(Rect::new(bx, y, 10, h), master::MIDNIGHT);
            let bh = ((split as i64 * h as i64) / top as i64).max(2) as i32;
            canvas.fill_rect(Rect::new(bx, y + h - bh, 10, bh), master::SKY);
            canvas.fill_rect(Rect::new(bx, y + h - bh, 10, 1), WHITE);
            let n = format!("{}", i + 1);
            label(canvas, &n, (bx + 3, y + h + 3), DIM, Small::Label);
        }
    }

    /// Record tab `k`: a well with its name and key, shut or lighting
    /// as its bay would be, its NEW tag, the focus ring.
    fn draw_tab(&self, canvas: &mut Canvas, board: &LaunchBoard, k: usize) {
        let station = TABS[k];
        let r = board.tabs[k];
        let light = rules::bay(&self.progress, station);
        let shut = matches!(light, Light::Shut { .. });
        let lamp = Lamp::Bay(station.index());
        let (down, lit, flash) = self.lamp_look(lamp, !shut);
        cabinet::well(canvas, r, None);
        note_box(r);
        if down > 0 {
            let shutter = Rect::new(r.x, r.y, r.w, r.h * down / 15);
            canvas.fill_rect(shutter, master::NIGHT);
            let mut y = shutter.y + 3;
            while y < shutter.y + shutter.h {
                canvas.fill_rect(Rect::new(shutter.x, y, shutter.w, 1), master::DUSK);
                y += 4;
            }
        }
        let ink = if lit { WHITE } else { DIM };
        let name = station.sign();
        let words = Rect::new(r.x + 6, r.y + 5, pixelfont::text_size(name, 2).0 + 4, 16);
        canvas.fill_rect(words, master::BLACK);
        note_box(words);
        label(canvas, name, (r.x + 8, r.y + 7), ink, 2);
        if shut && down == 15 {
            let back = Rect::new(r.x + r.w - 32, r.y + 8, 28, 10);
            canvas.fill_rect(back, master::BLACK);
            note_box(back);
            label(
                canvas,
                "SHUT",
                (r.x + r.w - 30, r.y + 10),
                DIM,
                Small::Status,
            );
        } else {
            let key = format!("{}", k + 1);
            cabinet::key_cap(canvas, Rect::new(r.x, r.y + 5, r.w - 1, 14), &key);
        }
        if flash {
            canvas.outline(Rect::new(r.x - 2, r.y - 2, r.w + 4, r.h + 4), WHITE, 1);
        }
        let lighting = matches!(self.lighting(), Some((now, _)) if now == lamp);
        let blink_on = self.steps % NEW_PERIOD < NEW_PERIOD * 2 / 3;
        if light == Light::New && down == 0 && !lighting && blink_on {
            new_tag(canvas, (words.x + words.w + 2, r.y + 7), 1);
        }
        if self.hub.focus == Focus::Bay(station.index()) {
            focus_ring(canvas, r);
        }
    }

    /// The launch bay: the fighter on its deck and LAUNCH (dim while the
    /// cursor's card is shut); with a run saved, NEW RUN and RESUME.
    fn draw_launch_bay(&self, canvas: &mut Canvas, layout: &Layout, board: &LaunchBoard) {
        let wall = &layout.hangar;
        let area = whole(layout);
        let bay = board.bay;
        canvas.fill_rect(bay, master::BLACK);
        hazard(
            canvas,
            Rect::new(bay.x, bay.y, bay.w, 4),
            master::BROWN,
            0,
            area,
        );
        canvas.fill_rect(Rect::new(bay.x, bay.y + 4, bay.w, 1), master::DUSK);
        let nudged = self.nudged();
        if let Some((zone, _)) = self.resume_offer() {
            let fresh = wall.fresh;
            draw_box(canvas, fresh, None);
            let asked = self.drop_asked().is_some();
            let (text, ink) = if asked {
                canvas.outline(fresh, master::RED, 1);
                (SURE, master::RED)
            } else {
                (NEW_RUN, WHITE)
            };
            centered(canvas, text, center(fresh), ink, 2);
            if self.hub.focus == Focus::Fresh {
                focus_ring(canvas, fresh);
            }
            let resume = wall.resume;
            draw_box(canvas, resume, None);
            if nudged {
                canvas.outline(resume, GOLD, 1);
            }
            let ink = if nudged { GOLD } else { WHITE };
            let (px, py) = center(resume);
            centered(canvas, assist::RESUME_WORD, (px, py - 8), ink, 2);
            let zone = format!("ZONE {zone}");
            match self.resume_mode() {
                Some(mode) => {
                    let text = format!("{zone} {mode}");
                    centered(canvas, &text, (px, py + 10), master::SKY, Small::Label);
                }
                None => {
                    centered(canvas, &zone, (px, py + 9), master::SKY, 2);
                }
            }
            if self.hub.focus == Focus::Launch {
                focus_ring(canvas, resume);
            }
            return;
        }
        let shut = matches!(self.card_light(self.board_card()), Light::Shut { .. });
        self.draw_deck(canvas, layout, !shut);
        let plate = wall.launch;
        draw_box(canvas, plate, None);
        let ink = match (nudged, shut) {
            (true, _) => GOLD,
            (false, true) => DIM,
            (false, false) => WHITE,
        };
        if nudged {
            canvas.outline(plate, GOLD, 1);
        } else if shut {
            canvas.outline(plate, master::GREY, 1);
        }
        self.draw_launch_words(canvas, layout, ink);
    }
}
