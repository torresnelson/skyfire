//! Tests of the desktop cabinet (`game::desktop`,
//! `plans/claude/2026-12-13-pc-look-plan.md` item 1): which windows get
//! it, where its field lands on real desktop screens, clicks through
//! the shown box, and its art (wells, bezel, a hangar that fills the
//! wall). The per-screen checks every layout shares (text inside its
//! box, no blends, buttons, the screenshot set) run the cabinet too:
//! their layout lists name `desktop()`.

use super::*;
use crate::game::draw::retro8::cabinet;
use bevy::math::Vec2;
use sandbox_ui::display::{Scaling, shown};
use sandbox_ui::pixel::measure::off_master;
use sandbox_ui::pixel::palette::{self as master, BLACK, WHITE};
use sandbox_ui::pointer::window_to_canvas;

#[test]
fn desktop_windows_fly_in_the_cabinet_and_phones_do_not() {
    // Logical px (CSS px in the browser): the cabinet from 1280 x 672.
    let cabinet = [
        (1280.0, 672.0),
        (1280.0, 720.0),
        (1366.0, 768.0),
        (1366.0, 705.0),
        (1536.0, 864.0),
        (1920.0, 1080.0),
        (1920.0, 1017.0),
        (2560.0, 1440.0),
        (1366.0, 1024.0),
    ];
    for window in cabinet {
        assert_eq!(layout_kind(window), LayoutKind::Cabinet, "{window:?}");
    }
    let sideways = [
        (844.0, 390.0),
        (932.0, 430.0),
        (915.0, 412.0),
        (1024.0, 768.0),
        (1279.0, 900.0),
        (1600.0, 671.0),
    ];
    for window in sideways {
        assert_eq!(layout_kind(window), LayoutKind::Landscape, "{window:?}");
    }
    for window in [
        (390.0, 844.0),
        (430.0, 932.0),
        (768.0, 1024.0),
        (1080.0, 1920.0),
    ] {
        assert_eq!(layout_kind(window), LayoutKind::Portrait, "{window:?}");
    }
    assert_eq!(desktop().size, DESKTOP_SIZE);
    assert!(desktop().cabinet && !landscape().cabinet && !portrait().cabinet);
}

#[test]
fn the_field_lands_on_whole_pixels_on_desktop_screens() {
    // Device px: the shown box and the field's box inside it.
    let field = desktop().field_rect();
    let (w, h) = DESKTOP_SIZE;
    let cases = [
        ((1920.0, 1080.0), 3, (0.0, 36.0), (600, 60, 720, 960)),
        ((1920.0, 1017.0), 3, (0.0, 4.0), (600, 28, 720, 960)),
        ((1366.0, 768.0), 2, (43.0, 48.0), (443, 64, 480, 640)),
        ((2560.0, 1440.0), 4, (0.0, 48.0), (800, 80, 960, 1280)),
    ];
    for ((sw, sh), k, (bx, by), expected) in cases {
        let box_ = shown(sw, sh, w as f32, h as f32);
        assert_eq!(box_.scaling, Scaling::Whole(k), "{sw} x {sh}");
        assert_eq!((box_.x, box_.y), (bx, by), "{sw} x {sh}");
        let k = k as i32;
        let at = (
            box_.x as i32 + field.x * k,
            box_.y as i32 + field.y * k,
            field.w * k,
            field.h * k,
        );
        assert_eq!(at, expected, "{sw} x {sh}");
    }
    // The sideways canvas could only reach 1366 x 768 through the sharp
    // path; the cabinet is whole there.
    assert!(matches!(
        shown(1366.0, 768.0, 560.0, 336.0).scaling,
        Scaling::Sharp(_)
    ));
}

#[test]
fn clicks_land_on_the_cabinet_buttons() {
    // A click in the middle of PAUSE, as the window reports it (logical
    // px at a pixel ratio), maps through the shown box onto PAUSE.
    let layout = desktop();
    let pause = layout.buttons[0].rect;
    assert_eq!(layout.buttons[0].action, "pause");
    let (cx, cy) = center(pause);
    for (window, ratio) in [
        ((1920.0, 1080.0), 1.0),
        ((1366.0, 768.0), 1.0),
        ((2560.0, 1440.0), 1.0),
        ((1536.0, 864.0), 1.25),
        ((1280.0, 720.0), 2.0),
    ] {
        let size = (DESKTOP_SIZE.0 as f32, DESKTOP_SIZE.1 as f32);
        let (bx, by, bw, bh) = sandbox_ui::display::shown_logical(window, ratio, size).rect();
        let at = Vec2::new(
            bx + (cx as f32 + 0.5) * bw / size.0,
            by + (cy as f32 + 0.5) * bh / size.1,
        );
        let window_size = Vec2::new(window.0, window.1);
        let pos = window_to_canvas(at, window_size, ratio, DESKTOP_SIZE, DESKTOP_SIZE);
        assert_eq!(pos, (cx, cy), "{window:?} at {ratio}");
        let mut game = playing();
        press(&mut game, &layout, FINGER, pos);
        game.handle(Event::Release { id: FINGER }, &layout);
        assert_eq!(game.phase, Phase::Paused, "{window:?} at {ratio}");
    }
}

/// `game` drawn in the cabinet.
fn cabinet_frame(game: &Game) -> Canvas {
    let layout = desktop();
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
    canvas
}

#[test]
fn the_consoles_sink_every_box_into_a_well() {
    // No white frame line anywhere on the consoles in play: the stat
    // boxes and buttons are wells, their names engraved in silver.
    let layout = desktop();
    let canvas = cabinet_frame(&playing());
    let field = layout.field_rect();
    let mut stray = Vec::new();
    for &(_, rect) in &layout.stat_boxes {
        let edges = [
            (rect.x, rect.y),
            (rect.x + rect.w - 1, rect.y + rect.h / 2),
            (rect.x + rect.w / 2, rect.y + rect.h - 1),
        ];
        for (x, y) in edges {
            if canvas.get(x, y) == Some(WHITE) {
                stray.push((x, y));
            }
        }
        // Sunk: the shadow above and the lit lip below.
        assert_eq!(canvas.get(rect.x + 4, rect.y - 1), Some(master::SPACE));
        assert_eq!(canvas.get(rect.x + 4, rect.y + rect.h), Some(master::NIGHT));
    }
    assert!(stray.is_empty(), "{stray:?}");
    // Every button carries its key cap.
    for button in &layout.buttons {
        assert!(
            cabinet::key_of(button.action).is_some(),
            "{}",
            button.action
        );
    }
    // The bezel's lit outer line on the top and left of the field.
    assert_eq!(canvas.get(field.x - 7, field.y + 40), Some(master::DIM));
    assert_eq!(canvas.get(field.x + 40, field.y - 7), Some(master::DIM));
    let whole = Rect::new(0, 0, layout.size.0, layout.size.1);
    assert_eq!(off_master(&canvas, whole), Vec::new());
    assert_eq!(canvas.blended(), 0);
}

#[test]
fn the_cabinet_hangar_fills_its_wall() {
    // The hangar has its own arrangement on the wider canvas: the wall
    // reaches both edges and the bays span it, 8 px in.
    let layout = desktop();
    let canvas = cabinet_frame(&Game::new(false, 1, 0));
    // (The rail band at the foot is dark, as sideways.)
    for y in [60, 160, 236] {
        for x in [2, layout.size.0 - 3] {
            assert_ne!(canvas.get(x, y), Some(BLACK), "wall at {x}, {y}");
        }
    }
    let bays = &layout.hangar.bays;
    assert_eq!(bays[0].x, 8);
    assert_eq!(bays[2].x + bays[2].w, layout.size.0 - 8);
    let door = layout.hangar.door;
    assert_eq!(door.x + door.w / 2, layout.size.0 / 2);
}

#[test]
fn calls_to_act_say_click_in_the_cabinet() {
    assert_eq!(cabinet::call_for("TAP TO GO ON", true), "CLICK TO GO ON");
    assert_eq!(cabinet::call_for("TAP TO GO ON", false), "TAP TO GO ON");
    assert_eq!(cabinet::call_for("LEAVE", true), "LEAVE");
    let mut paused = playing();
    key(&mut paused, Key::Pause);
    for (layout, words) in [(desktop(), "CLICK TO GO ON"), (landscape(), "TAP TO GO ON")] {
        let mut canvas = Canvas::new(layout.size.0, layout.size.1);
        let log = draw::log::record(|| paused.draw(&mut canvas, &layout));
        assert!(log.said.iter().any(|s| s.text == words), "{words}");
    }
}
