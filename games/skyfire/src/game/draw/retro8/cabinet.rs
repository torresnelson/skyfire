//! The desktop cabinet (`plans/claude/2026-12-13-pc-look-plan.md`,
//! item 1). On the 640 x 336 cabinet layout (`game::desktop`) the field
//! sits in a bevelled bezel between two consoles; the stat boxes become
//! wells sunk into the console plate, their names engraved above them,
//! and the buttons carry key caps. While `Game::draw` draws a cabinet
//! frame it holds a [`Guard`], so the shared `draw_box` sinks every box
//! off the field into a well without a new argument (boxes on the field,
//! the pause and game over boxes, keep their frames).
//!
//! Master colours only, one grid, no blends: plates are flat DUSK with
//! a lit NIGHT lip on the top and left and a BLACK foot, wells are
//! BLACK with a SPACE shadow above and a NIGHT lip below (sunk, lit
//! from the top left), the bezel steps DIM, NIGHT and DUSK. A stripe
//! of the sky's mood colour runs down each console's outer edge, so the
//! cabinet warms with the danger.

use super::*;
use std::cell::Cell;

thread_local! {
    /// The field while a cabinet frame is being drawn, else `None`.
    static FIELD: Cell<Option<Rect>> = const { Cell::new(None) };
}

/// Marks a cabinet frame (the field rect) until dropped.
pub struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        FIELD.with(|f| f.set(None));
    }
}

/// Starts a cabinet frame round `field`.
pub fn begin(field: Rect) -> Guard {
    FIELD.with(|f| f.set(Some(field)));
    Guard
}

/// Whether `rect` is a console box of a cabinet frame (off the field).
pub fn console_box(rect: Rect) -> bool {
    FIELD.with(|f| match f.get() {
        Some(field) => !overlaps(rect, field),
        None => false,
    })
}

/// Whether a cabinet frame is being drawn.
pub fn on() -> bool {
    FIELD.with(|f| f.get().is_some())
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

const PLATE: Rgb = master::DUSK;
const PLATE_LIT: Rgb = master::NIGHT;
const ENGRAVE: Rgb = master::SILVER;

/// A bevelled plate: flat body, lit lip on top and left, black foot.
fn plate(canvas: &mut Canvas, r: Rect) {
    canvas.fill_rect(r, PLATE);
    canvas.fill_rect(Rect::new(r.x, r.y, r.w, 1), PLATE_LIT);
    canvas.fill_rect(Rect::new(r.x, r.y, 1, r.h), PLATE_LIT);
    canvas.fill_rect(Rect::new(r.x, r.y + r.h - 1, r.w, 1), master::BLACK);
    canvas.fill_rect(Rect::new(r.x + r.w - 1, r.y, 1, r.h), master::BLACK);
}

/// A 3 x 3 rivet at `(x, y)`: a lit pixel top left, a dark foot.
fn rivet(canvas: &mut Canvas, (x, y): (i32, i32)) {
    canvas.fill_rect(Rect::new(x, y, 2, 2), master::NIGHT);
    canvas.fill_rect(Rect::new(x, y, 1, 1), master::DIM);
    canvas.fill_rect(Rect::new(x + 2, y, 1, 3), master::BLACK);
    canvas.fill_rect(Rect::new(x, y + 2, 3, 1), master::BLACK);
}

/// Horizontal vent slots in `r`: BLACK slots with a NIGHT lip under.
fn vents(canvas: &mut Canvas, r: Rect) {
    let mut y = r.y;
    while y + 2 <= r.y + r.h {
        canvas.fill_rect(Rect::new(r.x, y, r.w, 1), master::BLACK);
        canvas.fill_rect(Rect::new(r.x + 1, y + 1, r.w - 1, 1), PLATE_LIT);
        y += 4;
    }
}

/// The two consoles, the mood stripes and the key legend, under the
/// HUD.
pub fn consoles(canvas: &mut Canvas, layout: &Layout, mood: Rgb) {
    let (w, h) = layout.size;
    let field = layout.field_rect();
    let left = Rect::new(4, 4, field.x - 16, h - 8);
    let rx = field.x + field.w + 12;
    let right = Rect::new(rx, 4, w - 4 - rx, h - 8);
    for side in [left, right] {
        plate(canvas, side);
        for (x, y) in [
            (side.x + 3, side.y + 3),
            (side.x + side.w - 6, side.y + 3),
            (side.x + 3, side.y + side.h - 6),
            (side.x + side.w - 6, side.y + side.h - 6),
        ] {
            rivet(canvas, (x, y));
        }
    }
    // The mood stripes, on each console's outer edge.
    canvas.fill_rect(Rect::new(left.x + 2, left.y + 10, 3, left.h - 20), mood);
    canvas.fill_rect(
        Rect::new(right.x + right.w - 5, right.y + 10, 3, right.h - 20),
        mood,
    );
    // The key legend under BOMB, engraved.
    let x = right.x + 10;
    let y = right.y + right.h - 30;
    widgets::label(canvas, "ARROWS, WASD: MOVE", (x, y), ENGRAVE, 1);
    widgets::label(canvas, "SPACE, J: FIRE", (x, y + 12), ENGRAVE, 1);
    vents(canvas, Rect::new(right.x + right.w - 40, y + 12, 28, 10));
}

/// The bezel round the field: 8 px of stepped metal, lit from the top
/// left, a bolt in each corner and in the middle of each side.
pub fn bezel(canvas: &mut Canvas, field: Rect) {
    // From the outside in: (lit top and left, shaded bottom and right).
    let rings = [
        (master::BLACK, master::BLACK),
        (master::DIM, master::MIDNIGHT),
        (master::NIGHT, master::DUSK),
        (master::NIGHT, master::DUSK),
        (master::NIGHT, master::DUSK),
        (master::NIGHT, master::DUSK),
        (master::DUSK, master::NIGHT),
        (master::BLACK, master::BLACK),
    ];
    let n = rings.len() as i32;
    for (i, &(lit, shade)) in rings.iter().enumerate() {
        let i = i as i32;
        let r = Rect::new(
            field.x - n + i,
            field.y - n + i,
            field.w + 2 * (n - i),
            field.h + 2 * (n - i),
        );
        canvas.fill_rect(Rect::new(r.x, r.y, r.w, 1), lit);
        canvas.fill_rect(Rect::new(r.x, r.y, 1, r.h), lit);
        canvas.fill_rect(Rect::new(r.x, r.y + r.h - 1, r.w, 1), shade);
        canvas.fill_rect(Rect::new(r.x + r.w - 1, r.y + 1, 1, r.h - 1), shade);
    }
    let (x0, y0) = (field.x - 6, field.y - 6);
    let (x1, y1) = (field.x + field.w + 3, field.y + field.h + 3);
    let (xm, ym) = (field.x + field.w / 2 - 1, field.y + field.h / 2 - 1);
    for at in [
        (x0, y0),
        (x1, y0),
        (x0, y1),
        (x1, y1),
        (xm, y0),
        (xm, y1),
        (x0, ym),
        (x1, ym),
    ] {
        rivet(canvas, at);
    }
}

/// A console well on `rect`: sunk into the plate (a SPACE shadow on the
/// top and left, a NIGHT lip on the bottom and right), BLACK inside,
/// its name engraved on the plate above it.
pub fn well(canvas: &mut Canvas, rect: Rect, name: Option<&str>) {
    let (x, y, w, h) = (rect.x, rect.y, rect.w, rect.h);
    canvas.fill_rect(Rect::new(x - 1, y - 1, w + 2, 1), master::SPACE);
    canvas.fill_rect(Rect::new(x - 1, y - 1, 1, h + 2), master::SPACE);
    canvas.fill_rect(Rect::new(x, y + h, w + 1, 1), PLATE_LIT);
    canvas.fill_rect(Rect::new(x + w, y, 1, h + 1), PLATE_LIT);
    canvas.fill_rect(rect, master::BLACK);
    // An inner line, one step up from black, on the well's floor top.
    canvas.fill_rect(Rect::new(x, y, w, 1), master::SPACE);
    if let Some(name) = name {
        widgets::label(canvas, name, (x + 1, y - 10), ENGRAVE, 1);
    }
}

/// The key cap a button of the cabinet shows: the key that does what a
/// click on it does (`main.rs`'s `key_for`).
pub fn key_of(action: &str) -> Option<&'static str> {
    match action {
        "active" => Some("E"),
        "bomb" => Some("B"),
        "pause" => Some("P"),
        widgets::SOUND => Some("M"),
        _ => None,
    }
}

/// A key cap reading `key` in the top right corner of `rect`.
pub fn key_cap(canvas: &mut Canvas, rect: Rect, key: &str) {
    let cap = Rect::new(rect.x + rect.w - 14, rect.y + 3, 11, 11);
    canvas.fill_rect(cap, master::BLACK);
    let body = Rect::new(cap.x + 1, cap.y + 1, cap.w - 2, cap.h - 2);
    canvas.fill_rect(body, master::GUNMETAL);
    canvas.fill_rect(Rect::new(body.x, body.y, body.w, 1), master::SILVER);
    canvas.fill_rect(
        Rect::new(body.x, body.y + body.h - 1, body.w, 1),
        master::NIGHT,
    );
    widgets::label(canvas, key, (cap.x + 3, cap.y + 2), master::WHITE, 1);
}

/// Turns a box drawn by the shared widgets (white and blue frame lines)
/// into a well, keeping what is inside it.
pub fn rewell(canvas: &mut Canvas, rect: Rect) {
    canvas.outline(rect, master::BLACK, 1);
    let inner = Rect::new(rect.x + 2, rect.y + 2, rect.w - 4, rect.h - 4);
    canvas.outline(inner, master::BLACK, 1);
    let (x, y, w, h) = (rect.x, rect.y, rect.w, rect.h);
    canvas.fill_rect(Rect::new(x - 1, y - 1, w + 2, 1), master::SPACE);
    canvas.fill_rect(Rect::new(x - 1, y - 1, 1, h + 2), master::SPACE);
    canvas.fill_rect(Rect::new(x, y + h, w + 1, 1), PLATE_LIT);
    canvas.fill_rect(Rect::new(x + w, y, 1, h + 1), PLATE_LIT);
}

thread_local! {
    /// Whether the screen being drawn is the cabinet's (any phase, the
    /// hangar included).
    static DESK: Cell<bool> = const { Cell::new(false) };
}

/// Marks a frame drawn in the cabinet layout, until dropped.
pub struct Desk(bool);

impl Drop for Desk {
    fn drop(&mut self) {
        DESK.with(|d| d.set(self.0));
    }
}

/// Starts a frame drawn in the cabinet layout (`cabinet`) or another.
pub fn desk(cabinet: bool) -> Desk {
    Desk(DESK.with(|d| d.replace(cabinet)))
}

/// `text`, a call to act starting with TAP, in the words of the screen
/// being drawn: CLICK in the cabinet, where a mouse and keys fly (its
/// buttons carry key caps); TAP elsewhere. `TAP TO GO ON` becomes
/// `CLICK: GO ON`, the hangar's `ESC: BACK` form, two letters shorter
/// than `CLICK TO`, so the longest call keeps its margin in its box
/// (`CALL_MARGIN`).
pub fn call(text: &str) -> std::borrow::Cow<'_, str> {
    call_for(text, DESK.with(Cell::get))
}

/// [`call`] for a layout that is (`cabinet`) or is not the cabinet.
pub fn call_for(text: &str, cabinet: bool) -> std::borrow::Cow<'_, str> {
    if !cabinet {
        return text.into();
    }
    if let Some(rest) = text.strip_prefix("TAP TO ") {
        return format!("CLICK: {rest}").into();
    }
    match text.strip_prefix("TAP ") {
        Some(rest) => format!("CLICK {rest}").into(),
        None => text.into(),
    }
}

/// The least room, canvas px, a call to act keeps each side of the box
/// it is drawn in, in the cabinet (a test holds every call to it).
#[cfg(test)]
pub const CALL_MARGIN: i32 = 6;
