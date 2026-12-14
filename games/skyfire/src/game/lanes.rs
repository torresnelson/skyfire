//! Where the route chart and the gate stand (round fifteen,
//! `plans/claude/ui/skyfire-round15.md`; the chart is option A of
//! `plans/claude/ui/2026-12-13-lane-map-options.md`).
//!
//! The route chart takes the whole canvas between legs. On a wide canvas
//! (the cabinet and a phone held sideways) legs run left to right and
//! lanes are rows; upright, legs run bottom to top like the flight and
//! lanes are columns. Every node is a card (its name, danger and what it
//! pays), the zone boss closes the chart, and SHIP and NEXT strips sit
//! under it. Chart places are canvas pixels, from the layout's size.
//!
//! The gate's boons are rows, BANK and DIVE two cards, in field pixels
//! (the field is 240 x 320), so the gate draws the same in every layout.

use super::{Game, Layout};
use sandbox_ui::Rect;
use skyfire_core::Tint;
use skyfire_core::route::{LANES, MIDDLE, ZONE_LEGS};

/// The panel the gate draws in: the field down to the foot's status row
/// (scrap and gun, field y 306 on), black, so nothing reads against a
/// busy starfield.
pub const PANEL: (i32, i32, i32, i32) = (4, 4, 232, 302);

/// The route chart's shape: legs left to right on a wide canvas, bottom
/// to top on an upright one.
pub fn chart_wide(layout: &Layout) -> bool {
    layout.size.0 > layout.size.1
}

/// The chart's panel: the whole canvas but a 2 px margin.
pub fn chart_panel(layout: &Layout) -> Rect {
    let (w, h) = layout.size;
    Rect::new(2, 2, w - 4, h - 4)
}

/// Wide chart: the margin each side, the gap between leg columns (the
/// links run in it), the first card row's top, a card's height and the
/// gap between rows.
pub const WIDE_MARGIN: i32 = 12;
pub const WIDE_GAP: i32 = 24;
pub const WIDE_TOP: i32 = 38;
pub const WIDE_CARD_H: i32 = 56;
pub const WIDE_ROW_GAP: i32 = 8;
/// The strips under the wide chart: their top and height; SHIP's width.
pub const WIDE_STRIP_Y: i32 = 228;
pub const WIDE_STRIP_H: i32 = 98;
pub const WIDE_SHIP_W: i32 = 172;
/// The header's text row (zone, gate, multiplier) and, wide, the leg
/// names' row over the columns.
pub const HEADER_Y: i32 = 10;
pub const LEG_NAME_Y: i32 = 28;

/// Upright chart: the first column's left, a card's size and the gap
/// between columns (three columns fill the canvas's width), each leg's
/// card top (A, B, C), the boss card, the strips and the help's centre
/// row. A card is 116 x 94 CSS px on a 390 px wide phone, 9 apart.
pub const TALL_X: i32 = 8;
pub const TALL_CARD: (i32, i32) = (76, 62);
pub const TALL_GAP: i32 = 6;
pub const TALL_ROW_Y: [i32; 3] = [276, 206, 136];
pub const TALL_BOSS: (i32, i32, i32, i32) = (48, 28, 160, 100);
pub const TALL_NEXT: (i32, i32, i32, i32) = (8, 350, 240, 72);
pub const TALL_SHIP: (i32, i32, i32, i32) = (8, 432, 240, 38);
pub const TALL_HELP_Y: i32 = 486;

/// A wide chart's card width: four leg columns (A, B, C and the boss)
/// with `WIDE_GAP` between, inside `WIDE_MARGIN`. 116 px on the
/// sideways phone (560), 136 in the cabinet (640).
pub fn wide_card_w(layout: &Layout) -> i32 {
    (layout.size.0 - 2 * WIDE_MARGIN - 3 * WIDE_GAP) / 4
}

/// The left of leg column `leg` (1 is A, 4 the boss) on a wide chart.
fn wide_col_x(layout: &Layout, leg: u32) -> i32 {
    let k = leg.clamp(1, ZONE_LEGS) as i32 - 1;
    WIDE_MARGIN + k * (wide_card_w(layout) + WIDE_GAP)
}

/// The card of the node at `leg` (1 is A) in `lane`, canvas px; leg D's
/// is the boss card ([`chart_boss`]).
pub fn chart_card(layout: &Layout, leg: u32, lane: usize) -> Rect {
    let lane = lane.min(LANES - 1);
    if leg >= ZONE_LEGS {
        return chart_boss(layout);
    }
    let leg = leg.max(1);
    if chart_wide(layout) {
        let y = WIDE_TOP + lane as i32 * (WIDE_CARD_H + WIDE_ROW_GAP);
        Rect::new(wide_col_x(layout, leg), y, wide_card_w(layout), WIDE_CARD_H)
    } else {
        let (w, h) = TALL_CARD;
        let x = TALL_X + lane as i32 * (w + TALL_GAP);
        Rect::new(x, TALL_ROW_Y[leg as usize - 1], w, h)
    }
}

/// The zone boss's card: the last column of a wide chart, all three
/// rows tall; the top of an upright one.
pub fn chart_boss(layout: &Layout) -> Rect {
    if chart_wide(layout) {
        let x = wide_col_x(layout, ZONE_LEGS);
        let rows = LANES as i32;
        let h = rows * WIDE_CARD_H + (rows - 1) * WIDE_ROW_GAP;
        Rect::new(x, WIDE_TOP, wide_card_w(layout), h)
    } else {
        let (x, y, w, h) = TALL_BOSS;
        Rect::new(x, y, w, h)
    }
}

/// Where a link from the card of `leg` in `lane` to the next leg's card
/// in `to` leaves and arrives (canvas px): from the right edge to the
/// left edge when wide, from the top to the foot upright. Legs A and D
/// stand in the middle lane; a link into the boss arrives level with
/// its leg C card (wide) or under its lane (upright).
pub fn link_ends(layout: &Layout, leg: u32, lane: usize, to: usize) -> ((i32, i32), (i32, i32)) {
    let lane = if leg == 1 { MIDDLE } else { lane };
    let a = chart_card(layout, leg, lane);
    let b = chart_card(layout, leg + 1, to);
    let into_boss = leg + 1 >= ZONE_LEGS;
    if chart_wide(layout) {
        let from = (a.x + a.w, a.y + a.h / 2);
        let y = if into_boss { from.1 } else { b.y + b.h / 2 };
        (from, (b.x - 1, y))
    } else {
        let from = (a.x + a.w / 2, a.y - 1);
        let x = if into_boss {
            from.0.clamp(b.x + 8, b.x + b.w - 9)
        } else {
            b.x + b.w / 2
        };
        (from, (x, b.y + b.h))
    }
}

/// The SHIP strip under the chart.
pub fn chart_ship(layout: &Layout) -> Rect {
    if chart_wide(layout) {
        Rect::new(WIDE_MARGIN, WIDE_STRIP_Y, WIDE_SHIP_W, WIDE_STRIP_H)
    } else {
        let (x, y, w, h) = TALL_SHIP;
        Rect::new(x, y, w, h)
    }
}

/// The NEXT strip: the stop under the cursor in full.
pub fn chart_next(layout: &Layout) -> Rect {
    if chart_wide(layout) {
        let x = WIDE_MARGIN + WIDE_SHIP_W + 8;
        let w = layout.size.0 - WIDE_MARGIN - x;
        Rect::new(x, WIDE_STRIP_Y, w, WIDE_STRIP_H)
    } else {
        let (x, y, w, h) = TALL_NEXT;
        Rect::new(x, y, w, h)
    }
}

/// The chart's help line's centre: in the NEXT strip's foot when wide,
/// at the canvas's foot upright.
pub fn chart_help(layout: &Layout) -> (i32, i32) {
    if chart_wide(layout) {
        let next = chart_next(layout);
        (next.x + next.w / 2, next.y + next.h - 16)
    } else {
        (layout.size.0 / 2, TALL_HELP_Y)
    }
}

/// The panel in field pixels.
pub fn panel() -> Rect {
    let (x, y, w, h) = PANEL;
    Rect::new(x, y, w, h)
}

/// A field rect in canvas pixels.
pub fn on_canvas(rect: Rect, layout: &Layout) -> Rect {
    Rect::new(
        rect.x + layout.field.0,
        rect.y + layout.field.1,
        rect.w,
        rect.h,
    )
}

/// The gate's title (`GATE 2`), a rung's name (scale 3) and the note
/// under it.
pub const GATE_TITLE_Y: i32 = 20;
pub const RUNG_Y: i32 = 44;
pub const GATE_NOTE_Y: i32 = 66;
/// The boon rows: full width, this tall, from this row down, this far
/// apart. 341 x 73 CSS px upright, 260 x 56 sideways.
pub const BOON_ROW: (i32, i32, i32, i32) = (8, 82, 224, 48);
pub const BOON_PITCH: i32 = 56;
/// `TAKE ONE` under the boons.
pub const BOON_CALL_Y: i32 = 262;
/// The boon taken, said over BANK and DIVE.
pub const TOOK_Y: i32 = 84;
/// BANK and DIVE, left and right, inside the panel's frame, 8 px apart.
pub const CHOICE_CARDS: [(i32, i32, i32, i32); 2] = [(12, 96, 104, 120), (124, 96, 104, 120)];
/// The stakes in words under the cards (scale 2, 2 px apart), then the
/// next rung.
pub const STAKES_Y: [i32; 3] = [224, 240, 256];
pub const NEXT_RUNG_Y: i32 = 271;
/// The help at the panel's foot: its scale-2 line ends 8 px above the
/// panel's inner frame (round sixteen phase 2: at 296 the frame cut its
/// foot).
pub const HELP_Y: i32 = 286;

/// The fracture step (from `FRACTURE_GATE`, gate 3 since round
/// seventeen): the call over the cards, two full-width cards, the
/// multiplier line, then BACK.
/// Each card is 341 x 91 CSS px upright, 260 x 70 sideways, 8 px apart;
/// BACK 243 x 67 and 186 x 51.
pub const FRACTURE_CALL_Y: i32 = 84;
pub const FRACTURE_CARD: (i32, i32, i32, i32) = (8, 96, 224, 60);
pub const FRACTURE_PITCH: i32 = 68;
pub const FRACTURE_MUL_Y: i32 = 237;
pub const BACK_ROW: (i32, i32, i32, i32) = (40, 250, 160, 44);

/// Fracture card `index` (0 or 1).
pub fn fracture_card(index: usize) -> Rect {
    let (x, y, w, h) = FRACTURE_CARD;
    Rect::new(x, y + index.min(1) as i32 * FRACTURE_PITCH, w, h)
}

/// BACK, under the fracture cards: back to BANK and DIVE.
pub fn back_row() -> Rect {
    let (x, y, w, h) = BACK_ROW;
    Rect::new(x, y, w, h)
}

/// Boon row `index`.
pub fn boon_row(index: usize) -> Rect {
    let (x, y, w, h) = BOON_ROW;
    Rect::new(x, y + index as i32 * BOON_PITCH, w, h)
}

/// BANK (0) or DIVE (1).
pub fn choice_card(index: usize) -> Rect {
    let (x, y, w, h) = CHOICE_CARDS[index.min(1)];
    Rect::new(x, y, w, h)
}

/// The leg letter: A to D.
pub fn leg_letter(leg: u32) -> char {
    char::from(b'A' + (leg.clamp(1, ZONE_LEGS) - 1) as u8)
}

/// A zone and leg as the HUD and banners say it: `2-B`.
pub fn zone_leg(zone: u32, leg: u32) -> String {
    format!("{zone}-{}", leg_letter(leg))
}

/// Run leg `stage` (the records' count, zone 2's leg A is 5) as the
/// hangar and the LOG say it: `2-A`.
pub fn run_leg(stage: u32) -> String {
    zone_leg(skyfire_core::zone_of(stage), skyfire_core::leg_of(stage))
}

impl Game {
    /// The boss challenge beacon is lit this zone: its boss comes as a
    /// champion (`Field::beacon_lit`).
    pub fn beacon_lit(&self) -> bool {
        self.field.beacon_lit()
    }

    /// The tint this zone's champion wears: its own once it is up, and
    /// before it spawns the lit beacon's (`Field::champion_tint`); none
    /// while the beacon is unlit.
    pub fn champion_tint(&self) -> Option<Tint> {
        let crowned = self.field.boss.as_ref().and_then(|b| b.champion);
        crowned.or_else(|| self.field.champion_tint())
    }
}
