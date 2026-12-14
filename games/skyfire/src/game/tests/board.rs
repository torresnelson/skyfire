//! The desktop's launch board (`plans/claude/ui/2026-12-14-main-menu-options.md`,
//! option C): its places, the pointer (hover previews, a click flies),
//! the keys (arrows, Space, 1 to 5), shut cards, a saved run, the first
//! launch and the light-up. Phones keep the wall (`hub.rs`' tests).

use super::hub::{early, pilot, three_new, veteran_pilot};
use super::round16_ui::saved;
use super::*;
use crate::game::draw::wall::board::{
    ASSIST_LINE, BOARD_KEYS, BOARD_MOUSE, CARD_LINES, NORMAL_WIN, SAVED_KEYS,
};
use crate::game::hangar::Station;
use crate::game::hub::{Card, Focus, LaunchBoard, TABS};

const MOUSE: PointerId = PointerId::MouseLeft;

fn board(layout: &Layout) -> &LaunchBoard {
    layout
        .hangar
        .launch_board
        .as_ref()
        .expect("the launch board")
}

/// A click at `pos`, a second after the last input (no echo).
fn click(game: &mut Game, layout: &Layout, pos: (i32, i32)) {
    game.steps += 60;
    game.handle(Event::Press { id: MOUSE, pos }, layout);
    game.handle(Event::Release { id: MOUSE }, layout);
}

fn hover(game: &mut Game, layout: &Layout, pos: (i32, i32)) {
    game.handle(Event::Hover { pos }, layout);
}

fn desk_key(game: &mut Game, key: Key) {
    game.handle(Event::Key(key), &desktop());
}

fn card_centre(layout: &Layout, card: Card) -> (i32, i32) {
    let r = board(layout).cards[card.index()];
    (r.x + r.w / 2, r.y + r.h - 20)
}

fn said(game: &Game, layout: &Layout) -> Vec<String> {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    let log = draw::log::record(|| game.draw(&mut canvas, layout));
    log.said.into_iter().map(|s| s.text).collect()
}

#[test]
fn phones_keep_the_wall() {
    assert!(landscape().hangar.launch_board.is_none());
    assert!(portrait().hangar.launch_board.is_none());
    for layout in [landscape(), portrait()] {
        let words = said(&early(), &layout);
        for sign in ["MEDALS", "DAILY", "LAUNCH"] {
            assert!(words.iter().any(|w| w == sign), "{sign}");
        }
        assert!(!words.iter().any(|w| w == "PILOT"));
    }
}

#[test]
fn board_targets_fit_apart_and_are_big() {
    let layout = desktop();
    let wall = &layout.hangar;
    let b = board(&layout);
    let mut targets: Vec<(String, Rect)> = Vec::new();
    for (i, &r) in b.cards.iter().enumerate() {
        targets.push((Card::ALL[i].name().to_string(), r));
    }
    for (k, &r) in b.tabs.iter().enumerate() {
        targets.push((TABS[k].sign().to_string(), r));
    }
    targets.push(("launch".into(), wall.launch));
    targets.push(("fresh".into(), wall.fresh));
    targets.push(("sound".into(), wall.sound));
    targets.push(("full".into(), wall.full));
    let (w, h) = layout.size;
    for (name, r) in &targets {
        assert!(
            r.x >= 4 && r.y >= 4 && r.x + r.w <= w - 4 && r.y + r.h <= h - 4,
            "{name}"
        );
        // 44 device px at the smallest whole scale (2, 1366 x 768).
        assert!(r.w >= 22 && r.h >= 22, "{name}: {r:?}");
    }
    for (i, (a, ra)) in targets.iter().enumerate() {
        for (bn, rb) in &targets[i + 1..] {
            let apart = ra.x + ra.w + 4 <= rb.x
                || rb.x + rb.w + 4 <= ra.x
                || ra.y + ra.h + 4 <= rb.y
                || rb.y + rb.h + 4 <= ra.y;
            assert!(apart, "{a} {ra:?} and {bn} {rb:?}");
        }
    }
    // The HEAT card's arrows sit inside it, clear of each other.
    let heat = b.cards[Card::Heat.index()];
    for arrow in b.heat_arrows {
        assert!(inside_rect(heat, arrow), "{arrow:?}");
        assert!(arrow.w >= 22 && arrow.h >= 22);
    }
    // The launch bay holds its plates, the brief sits beside it.
    for plate in [wall.launch, wall.fresh, wall.resume] {
        assert!(inside_rect(b.bay, plate), "{plate:?}");
    }
    assert!(b.brief.x + b.brief.w < b.bay.x);
}

#[test]
fn hover_moves_the_cursor_and_picks_the_mode_but_never_flies() {
    let layout = desktop();
    let mut game = early();
    assert_eq!(game.board_card(), Card::Normal);
    hover(&mut game, &layout, card_centre(&layout, Card::Cadet));
    assert_eq!(game.board_card(), Card::Cadet);
    assert!(game.cadet, "CADET picked");
    assert_eq!(game.mode_label(), "< CADET >");
    // A shut HEAT: the cursor goes there, the mode stays.
    hover(&mut game, &layout, card_centre(&layout, Card::Heat));
    assert_eq!(game.board_card(), Card::Heat);
    assert!(game.cadet);
    assert!(said(&game, &layout).iter().any(|w| w == "TO OPEN HEAT:"));
    // A tab takes the focus; nothing opens.
    let log = board(&layout).tabs[0];
    hover(&mut game, &layout, center(log));
    assert_eq!(game.hub.focus, Focus::Bay(Station::Log.index()));
    assert_eq!(game.phase, Phase::Ready);
    assert!(game.hub.open.is_none());
    assert!(game.take_sounds().iter().all(|&s| s != "start"));
}

#[test]
fn a_click_on_an_open_card_flies_it() {
    let layout = desktop();
    for (card, pace) in [
        (Card::Cadet, skyfire_core::Pace::Cadet),
        (Card::Normal, skyfire_core::Pace::Full),
    ] {
        let mut game = early();
        click(&mut game, &layout, card_centre(&layout, card));
        assert_eq!(game.phase, Phase::Playing, "{card:?}");
        assert_eq!(game.field.pace(), pace, "{card:?}");
    }
    let mut heat = veteran_pilot();
    click(&mut heat, &layout, card_centre(&layout, Card::Heat));
    assert_eq!((heat.phase, heat.heat), (Phase::Playing, 3));
    let mut daily = veteran_pilot();
    click(&mut daily, &layout, card_centre(&layout, Card::Daily));
    assert_eq!(daily.phase, Phase::Playing);
    assert!(daily.daily_run);
    // CODE opens the seed entry, at once ready to type.
    let mut code = early();
    click(&mut code, &layout, card_centre(&layout, Card::Code));
    assert_eq!(code.phase, Phase::Ready);
    assert_eq!(code.hub.open.map(|o| o.station), Some(Station::Setup));
    assert!(code.typing());
    // FLY (the plate) flies the card under the cursor.
    let mut plate = early();
    hover(&mut plate, &layout, card_centre(&layout, Card::Cadet));
    click(&mut plate, &layout, center(layout.hangar.launch));
    assert_eq!(plate.phase, Phase::Playing);
    assert!(plate.cadet);
}

#[test]
fn a_shut_card_never_flies_and_says_how_it_opens() {
    let layout = desktop();
    for card in [Card::Heat, Card::Daily] {
        // A click: the nudge, the brief says how it opens.
        let mut game = early();
        game.take_sounds();
        click(&mut game, &layout, card_centre(&layout, card));
        assert_eq!(game.phase, Phase::Ready, "{card:?}");
        assert!(game.hub.open.is_none());
        assert_eq!(game.take_sounds(), ["nudge"], "{card:?}");
        let head = format!("TO OPEN {}:", card.name());
        assert!(said(&game, &layout).contains(&head), "{head}");
        // Space and the plate do not fly it either.
        desk_key(&mut game, Key::Fire);
        click(&mut game, &layout, center(layout.hangar.launch));
        assert_eq!(game.phase, Phase::Ready, "{card:?}");
    }
    // The conditions: HEAT's win, DAILY's zone at NORMAL with its pips.
    let words = said(&early(), &layout);
    for line in ["CLEAR ZONE 2", "ZONE 1-D", "AT NORMAL"] {
        assert!(words.iter().any(|w| w == line), "{line}");
    }
    // Never shut: CODE, from the first launch on.
    let first = Game::new(false, 1, 0);
    assert_eq!(
        first.card_light(Card::Code),
        crate::game::hangar::Light::Lit
    );
}

#[test]
fn keys_walk_the_cards_and_the_tabs() {
    let mut game = early();
    assert_eq!(game.hub.focus, Focus::Launch);
    desk_key(&mut game, Key::Left);
    assert_eq!((game.board_card(), game.cadet), (Card::Cadet, true));
    desk_key(&mut game, Key::Left);
    assert_eq!(game.board_card(), Card::Cadet, "no wrap");
    desk_key(&mut game, Key::Right);
    assert_eq!((game.board_card(), game.cadet), (Card::Normal, false));
    // Down to the tab under the card, along the tabs, Fire opens.
    desk_key(&mut game, Key::Down);
    assert_eq!(game.hub.focus, Focus::Bay(TABS[1].index()));
    desk_key(&mut game, Key::Left);
    assert_eq!(game.hub.focus, Focus::Bay(Station::Log.index()));
    desk_key(&mut game, Key::Fire);
    assert_eq!(game.hub.open.map(|o| o.station), Some(Station::Log));
    desk_key(&mut game, Key::Escape);
    assert!(game.hub.open.is_none());
    assert_eq!(game.hub.focus, Focus::Bay(Station::Log.index()));
    desk_key(&mut game, Key::Up);
    assert_eq!(game.hub.focus, Focus::Launch);
    // 1 to 5 open the tabs from anywhere.
    for (k, station) in TABS.into_iter().enumerate() {
        let mut game = early();
        let digit = char::from(b'1' + k as u8);
        desk_key(&mut game, Key::Type(digit));
        assert_eq!(game.hub.open.map(|o| o.station), Some(station), "{digit}");
    }
    // Space flies the card under the cursor.
    desk_key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.field.pace(), skyfire_core::Pace::Full);
}

#[test]
fn the_heat_card_steps_its_heat_by_keys_and_arrows() {
    let layout = desktop();
    let mut game = veteran_pilot();
    assert_eq!((game.board_card(), game.heat), (Card::Heat, 3));
    desk_key(&mut game, Key::Up);
    assert_eq!(game.heat, 1, "round the heats open");
    desk_key(&mut game, Key::Down);
    assert_eq!(game.heat, 3);
    let [left, right] = board(&layout).heat_arrows;
    click(&mut game, &layout, center(left));
    assert_eq!((game.heat, game.phase), (2, Phase::Ready));
    click(&mut game, &layout, center(right));
    assert_eq!((game.heat, game.phase), (3, Phase::Ready));
    assert!(said(&game, &layout).iter().any(|w| w == "HEAT 3"));
    // From NORMAL, Right onto HEAT picks the heat shown.
    desk_key(&mut game, Key::Left);
    assert_eq!(game.heat, 0);
    desk_key(&mut game, Key::Right);
    assert_eq!(game.heat, 3);
}

#[test]
fn a_saved_run_resumes_on_space_and_a_card_asks_first() {
    let layout = desktop();
    let mut game = saved(3, false);
    desk_key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    assert!(game.field.zone() > 1, "resumed");
    // A card's click asks DROP SAVED RUN?, a second click flies it.
    let mut game = saved(3, false);
    click(&mut game, &layout, card_centre(&layout, Card::Normal));
    assert_eq!(game.phase, Phase::Ready);
    assert!(game.drop_asked().is_some());
    assert!(said(&game, &layout).iter().any(|w| w == "DROP SAVED RUN?"));
    game.steps += 10;
    game.handle(
        Event::Press {
            id: MOUSE,
            pos: card_centre(&layout, Card::Normal),
        },
        &layout,
    );
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.field.zone(), 1, "a new run");
    // Keys: Up to NEW RUN, Fire asks, Fire flies.
    let mut game = saved(3, false);
    desk_key(&mut game, Key::Up);
    assert_eq!(game.hub.focus, Focus::Fresh);
    desk_key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Ready);
    desk_key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.field.zone(), 1);
    // RESUME's plate resumes.
    let mut game = saved(3, false);
    click(&mut game, &layout, center(layout.hangar.resume));
    assert!(game.field.zone() > 1);
}

#[test]
fn a_first_launch_shows_the_briefing_and_flies_on_any_click() {
    let layout = desktop();
    let first = || Game::new(false, 1, 0);
    let words = said(&first(), &layout);
    let legend = draw::drops_legend()[0];
    assert!(words.iter().any(|w| w == legend), "{legend}");
    assert!(words.iter().any(|w| w == "CLICK OR PRESS SPACE"));
    for tab in TABS {
        assert!(!words.iter().any(|w| w == tab.sign()), "no {tab:?} tab yet");
    }
    // No tab keys yet; the cursor is on NORMAL and Space flies it.
    let mut game = first();
    assert_eq!(game.board_card(), Card::Normal);
    desk_key(&mut game, Key::Type('1'));
    assert!(game.hub.open.is_none());
    desk_key(&mut game, Key::Fire);
    assert_eq!(game.phase, Phase::Playing);
    assert_eq!(game.field.pace(), skyfire_core::Pace::Full);
    // A click on the bare wall flies too; on a shut card it nudges.
    let mut game = first();
    click(&mut game, &layout, (320, 190));
    assert_eq!(game.phase, Phase::Playing);
    let mut game = first();
    click(&mut game, &layout, card_centre(&layout, Card::Heat));
    assert_eq!(game.phase, Phase::Ready);
}

#[test]
fn a_click_in_the_light_up_skips_and_a_card_still_flies() {
    let layout = desktop();
    let b = board(&layout).clone();
    let lit = |game: &mut Game| {
        for _ in 0..LIGHT_DELAY + 5 {
            game.step(NOTHING);
        }
        assert!(game.lighting().is_some());
    };
    // A tab (maybe lighting): skipped only.
    let mut game = three_new();
    lit(&mut game);
    game.handle(
        Event::Press {
            id: MOUSE,
            pos: center(b.tabs[2]),
        },
        &layout,
    );
    assert!(game.lighting().is_none(), "skipped");
    assert!(game.hub.open.is_none());
    // A card: skipped and flown.
    let mut game = three_new();
    lit(&mut game);
    game.handle(
        Event::Press {
            id: MOUSE,
            pos: card_centre(&layout, Card::Normal),
        },
        &layout,
    );
    assert_eq!(game.phase, Phase::Playing);
    // A tab lighting up draws shut until its turn, then its NEW tag.
    let mut game = three_new();
    lit(&mut game);
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    game.draw(&mut canvas, &layout);
}

#[test]
fn the_brief_tells_the_card_and_the_help_follows_the_input() {
    let layout = desktop();
    let mut game = early();
    let words = said(&game, &layout);
    for line in CARD_LINES.iter().flatten() {
        if *line != "HARDER RULES" && *line != "MORE POINTS" && *line != "TODAY'S ROUTE" {
            assert!(words.iter().any(|w| w == line), "{line}");
        }
    }
    assert!(words.iter().any(|w| w == NORMAL_WIN));
    assert!(words.iter().any(|w| w == "CHAIN 60"), "the pinned goal");
    // The words of the input in use.
    hover(&mut game, &layout, (0, 0));
    click(&mut game, &layout, (330, 300));
    assert!(said(&game, &layout).iter().any(|w| w == BOARD_MOUSE));
    desk_key(&mut game, Key::Right);
    desk_key(&mut game, Key::Left);
    assert!(said(&game, &layout).iter().any(|w| w == BOARD_KEYS));
    let mut held = saved(3, false);
    desk_key(&mut held, Key::Right);
    assert!(said(&held, &layout).iter().any(|w| w == SAVED_KEYS));
    // ASSIST on: the brief says what it costs.
    let mut assisted = early();
    assisted.assist.shield = true;
    assert!(said(&assisted, &layout).iter().any(|w| w == ASSIST_LINE));
    // A DAILY open: today's best to beat; CODE: the pace it flies at.
    let mut vet = veteran_pilot();
    hover(&mut vet, &layout, card_centre(&layout, Card::Daily));
    assert!(said(&vet, &layout).iter().any(|w| w == "BEAT TODAY'S BEST"));
    hover(&mut vet, &layout, card_centre(&layout, Card::Code));
    assert!(said(&vet, &layout).iter().any(|w| w == "AT HEAT 3 PACE"));
}

#[test]
fn a_pilot_new_to_heats_sees_the_heat_card_open() {
    let layout = desktop();
    let mut game = pilot(30, 6, 0);
    game.progress.heat = 1;
    game.enter_hangar();
    game.hub.skipped = true;
    assert_eq!(game.card_light(Card::Heat), crate::game::hangar::Light::New);
    hover(&mut game, &layout, card_centre(&layout, Card::Heat));
    assert_eq!(game.heat, 1);
    assert!(
        said(&game, &layout)
            .iter()
            .any(|w| w == "WIN TO OPEN HEAT 2")
    );
}

/// The launch board's screens for `screenshots` (the desktop only): the
/// cursor on each kind of card, a shut card clicked, the tabs' focus, a
/// saved run and its ask, a new heat, ASSIST on.
pub(super) fn board_shots(shot: &dyn Fn(&Game, &str), layout: &Layout) {
    let mut cadet = early();
    hover(&mut cadet, layout, card_centre(layout, Card::Cadet));
    shot(&cadet, "board-hover-cadet");
    let mut heat = early();
    click(&mut heat, layout, card_centre(layout, Card::Heat));
    shot(&heat, "board-shut-heat");
    let mut tab = early();
    desk_key(&mut tab, Key::Down);
    shot(&tab, "board-keys-tab");
    let mut vet = veteran_pilot();
    desk_key(&mut vet, Key::Right);
    desk_key(&mut vet, Key::Left);
    shot(&vet, "board-keys-heat");
    hover(&mut vet, layout, card_centre(layout, Card::Daily));
    shot(&vet, "board-hover-daily");
    hover(&mut vet, layout, card_centre(layout, Card::Code));
    shot(&vet, "board-hover-code");
    shot(&saved(3, true), "board-resume");
    let mut asked = saved(3, false);
    click(&mut asked, layout, card_centre(layout, Card::Normal));
    shot(&asked, "board-resume-asked");
    let mut new_heat = pilot(30, 6, 0);
    new_heat.progress.heat = 1;
    new_heat.enter_hangar();
    new_heat.hub.skipped = true;
    shot(&new_heat, "board-new-heat");
    let mut assisted = early();
    assisted.assist.shield = true;
    shot(&assisted, "board-assist");
}
