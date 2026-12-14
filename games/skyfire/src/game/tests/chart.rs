//! The route chart (`plans/claude/ui/2026-12-13-lane-map-options.md`,
//! option A; `draw/chart.rs`): every node named with its danger and pay
//! in every layout, hover shows without flying, a click or a key flies,
//! the help speaks the last input's words, nothing leaves its card.

use super::round15_ui::on_map;
use super::*;
use crate::game::draw::chart::{pay_long, pay_short};
use crate::game::draw::map::{MAP_HELP, MAP_KEYS, MAP_KEYS_TALL, MAP_MOUSE, MAP_MOUSE_TALL, Stop};
use crate::game::lanes;
use sandbox_ui::InputKind;
use skyfire_core::route::{LANES, MIDDLE, Map, ZONE_LEGS};
use skyfire_core::zone::Rung;

/// Every layout the chart is drawn in.
fn layouts() -> [Layout; 3] {
    [desktop(), landscape(), portrait()]
}

fn drawn(game: &Game, layout: &Layout) -> draw::log::Log {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    draw::log::record(|| game.draw(&mut canvas, layout))
}

fn within(outer: Rect, inner: Rect) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y + inner.h <= outer.y + outer.h
}

fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// The first seed whose zone-3 map has three B stops and a shop or a
/// beacon on leg C: the busiest chart.
pub(super) fn busy_seed() -> u64 {
    (1..)
        .find(|&seed| {
            let map = Map::new(seed, 3);
            let b = (0..LANES).filter(|&l| map.node(2, l).is_some()).count();
            let c: Vec<Node> = (0..LANES).filter_map(|l| map.node(3, l)).collect();
            b == 3 && c.contains(&Node::Beacon) && c.contains(&Node::Shop)
        })
        .unwrap()
}

/// The chart after leg A of zone 3 on [`busy_seed`].
pub(super) fn busy() -> Game {
    on_map(busy_seed(), 3, 1, MIDDLE)
}

/// The chart after leg B, in a lane leading to two stops when one does.
pub(super) fn busy_c() -> Game {
    let map = Map::new(busy_seed(), 3);
    let lane = (0..LANES)
        .filter(|&l| map.node(2, l).is_some())
        .max_by_key(|&l| map.next(2, l).len())
        .unwrap();
    on_map(busy_seed(), 3, 2, lane)
}

/// The route chart screens, written when `SKYFIRE_SHOTS` names a folder
/// (`skyfire-chart-*`): zone 1 after leg A, zone 3 after A and after B,
/// a mouse hovering the second stop, paused, and while it arms.
#[test]
fn chart_screens() {
    let Some(shots) = sandbox_ui::pixel::shots::Shots::from_env("skyfire-chart") else {
        return;
    };
    for (name, layout) in [
        ("desktop", desktop()),
        ("landscape", landscape()),
        ("portrait", portrait()),
    ] {
        let shot = |game: &Game, screen: &str| {
            let mut canvas = Canvas::new(layout.size.0, layout.size.1);
            game.draw(&mut canvas, &layout);
            shots.save(&format!("{name}-{screen}"), &canvas);
        };
        shot(&on_map(1, 1, 1, MIDDLE), "z1-a");
        let zone3 = || {
            let mut game = busy();
            game.field.lives = 2;
            game.field.bombs = 1;
            game.field.scrap = 37;
            game.field.ship.shield = false;
            game
        };
        shot(&zone3(), "z3-a");
        let mut hover = zone3();
        let next = hover.field.zone_leg() + 1;
        let lane = hover.field.choices()[1].0;
        let (x, y) = center(lanes::chart_card(&layout, next, lane));
        hover.handle(Event::Hover { pos: (x, y) }, &layout);
        hover.input = Some(InputKind::Mouse);
        shot(&hover, "z3-a-hover");
        let mut keys = zone3();
        keys.input = Some(InputKind::Keys);
        shot(&keys, "z3-a-keys");
        let mut touch = zone3();
        touch.input = Some(InputKind::Touch);
        shot(&touch, "z3-a-touch");
        shot(&busy_c(), "z3-b");
        let mut arming = busy();
        arming.field.leg = Leg::Route(0);
        shot(&arming, "z3-arming");
        let mut paused = busy();
        key(&mut paused, Key::Pause);
        shot(&paused, "z3-paused");
    }
}

/// The chart after leg A (`leg` 1) or B (2) of `zone` on `seed`, in a B
/// lane that leads on.
fn chart_at(seed: u64, zone: u32, leg: u32) -> Game {
    if leg == 1 {
        return on_map(seed, zone, 1, MIDDLE);
    }
    let map = Map::new(seed, zone);
    let lane = (0..LANES).find(|&l| map.node(2, l).is_some()).unwrap();
    on_map(seed, zone, 2, lane)
}

/// The words said inside `rect`.
fn words_in(log: &draw::log::Log, rect: Rect) -> Vec<String> {
    log.said
        .iter()
        .filter(|l| within(rect, l.rect))
        .map(|l| l.text.clone())
        .collect()
}

#[test]
fn every_node_is_named_with_its_danger_and_pay_in_every_layout() {
    for layout in layouts() {
        for seed in 1..=12 {
            for zone in [1, 2, 3, 5, 9] {
                for leg in [1, 2] {
                    let game = chart_at(seed, zone, leg);
                    let log = drawn(&game, &layout);
                    let stops = game.stops();
                    let map = &game.field.map;
                    for k in 1..ZONE_LEGS {
                        for (lane, &stop) in stops[k as usize - 1].iter().enumerate() {
                            let Some(node) = map.node(k, lane) else {
                                continue;
                            };
                            let card = lanes::chart_card(&layout, k, lane);
                            let words = words_in(&log, card);
                            let at =
                                format!("{:?} seed {seed} zone {zone} {k}/{lane}", layout.size);
                            assert!(words.iter().any(|w| w == node.name()), "{at}: {words:?}");
                            if stop == Some(Stop::Flown) {
                                assert!(words.iter().any(|w| w == "FLOWN"), "{at}");
                                continue;
                            }
                            let pay = pay_short(&game.field, node);
                            assert!(words.contains(&pay), "{at}: {words:?}");
                            match game.stop_danger(k, node) {
                                Some(d) => {
                                    assert!(words.contains(&d.to_string()), "{at}: {words:?}")
                                }
                                None => assert!(
                                    words.iter().any(|w| w.contains("NO") || w == "FIGHT"),
                                    "{at}: {words:?}"
                                ),
                            }
                        }
                    }
                    // The boss: its name, danger, pods and the gate.
                    let boss = lanes::chart_boss(&layout);
                    let words = words_in(&log, boss);
                    let d = game.stop_danger(ZONE_LEGS, Node::Boss).unwrap();
                    let name = map.boss.label(zone);
                    for want in [
                        name.to_string(),
                        d.to_string(),
                        pay_short(&game.field, Node::Boss),
                    ] {
                        assert!(words.contains(&want), "{want}: {words:?}");
                    }
                    assert!(
                        words
                            .iter()
                            .any(|w| w.contains("GATE") || Rung::at(zone).is_some())
                    );
                }
            }
        }
    }
}

#[test]
fn the_pay_words_follow_the_cores_pods() {
    // `Field::boss_pods`: two, three on a hard node; the zone boss
    // `ZONE_BOSS_PODS`, a champion one more.
    let game = busy();
    let field = &game.field;
    assert_eq!(pay_short(field, Node::Normal), "1 OF 2 PODS");
    assert_eq!(pay_short(field, Node::Hard), "1 OF 3 PODS");
    assert_eq!(pay_short(field, Node::Nest), "1 OF 2 RARE");
    assert_eq!(
        pay_short(field, Node::Boss),
        format!("1 OF {} PODS", skyfire_core::ZONE_BOSS_PODS)
    );
    let lit = super::round16_ui::lit(busy());
    let champion = skyfire_core::ZONE_BOSS_PODS + skyfire_core::CHAMPION_PODS;
    assert_eq!(
        pay_short(&lit.field, Node::Boss),
        format!("1 OF {champion} PODS")
    );
    // The shop: three shelves and the refit, four restocked.
    assert_eq!(pay_short(field, Node::Shop), "BUY 3 ITEMS");
    let mut restocked = busy();
    restocked.field.restock = true;
    assert_eq!(pay_short(&restocked.field, Node::Shop), "BUY 4 ITEMS");
    assert!(pay_long(field, Node::Shop)[1].starts_with("3 ITEMS 25-60, A REFIT 15"));
    let mut market = busy();
    market.field.stats.market = true;
    assert!(pay_long(&market.field, Node::Shop)[1].contains("15-36, A REFIT 9"));
    // The card's words fit a sideways phone's card at scale 1.
    for node in draw::NODES {
        let short = pay_short(&restocked.field, node);
        assert!(pixelfont::text_size(&short, 1).0 <= 68, "{short}");
    }
}

/// A press at `pos` by `id`, and its release.
fn click(game: &mut Game, layout: &Layout, id: PointerId, pos: (i32, i32)) {
    game.handle(Event::Press { id, pos }, layout);
    game.handle(Event::Release { id }, layout);
}

#[test]
fn hover_shows_a_stop_without_flying_it_and_a_click_flies_it() {
    for layout in layouts() {
        let mut game = busy();
        let next = game.field.zone_leg() + 1;
        let choices = game.field.choices();
        for (i, &(lane, node)) in choices.iter().enumerate().rev() {
            let card = lanes::chart_card(&layout, next, lane);
            game.handle(Event::Hover { pos: center(card) }, &layout);
            assert_eq!(game.route_cursor, i);
            assert_eq!(game.field.next_node, None, "hover flies nothing");
            assert!(matches!(game.field.leg, Leg::Route(_)));
            // NEXT tells the hovered stop.
            let log = drawn(&game, &layout);
            let next_words = words_in(&log, lanes::chart_next(&layout));
            assert!(
                next_words.iter().any(|w| w == node.name()),
                "{next_words:?}"
            );
        }
        // Off the cards a hover leaves the cursor where it was.
        let before = game.route_cursor;
        game.handle(Event::Hover { pos: (2, 2) }, &layout);
        assert_eq!(game.route_cursor, before);
        // A click on the second card flies it.
        let (lane, node) = choices[1];
        let card = lanes::chart_card(&layout, next, lane);
        click(&mut game, &layout, PointerId::MouseLeft, center(card));
        assert_eq!(game.field.next_node, Some(node));
        assert!(matches!(game.field.leg, Leg::Clear(_)));
    }
}

#[test]
fn arrows_walk_and_fire_flies_on_every_layout() {
    for layout in layouts() {
        let mut game = busy();
        let choices = game.field.choices();
        for k in [Key::Down, Key::Right, Key::Up, Key::Down] {
            game.handle(Event::Key(k), &layout);
        }
        let cursor = 2.min(choices.len() - 1);
        assert_eq!(game.route_cursor, cursor);
        game.handle(Event::Key(Key::Fire), &layout);
        assert_eq!(game.field.next_node, Some(choices[cursor].1));
    }
}

/// The text the chart's draw says, through the kit's text record.
fn kit_said(game: &Game, layout: &Layout) -> Vec<sandbox_ui::canvas::Said> {
    let mut canvas = Canvas::new(layout.size.0, layout.size.1);
    canvas.record_text(true);
    game.draw(&mut canvas, layout);
    canvas.said().to_vec()
}

#[test]
fn the_help_speaks_the_last_inputs_words() {
    use sandbox_ui::widgets::check_prompts;
    for layout in layouts() {
        let wide = lanes::chart_wide(&layout);
        let mut game = busy();
        // A key: the arrows and fire.
        game.handle(Event::Key(Key::Pause), &layout);
        game.handle(Event::Key(Key::Pause), &layout);
        assert_eq!(game.input, Some(InputKind::Keys));
        let keys = if wide { MAP_KEYS } else { MAP_KEYS_TALL };
        assert_eq!(game.map_help(&layout), keys);
        assert!(drawn(&game, &layout).said.iter().any(|l| l.text == keys));
        assert!(check_prompts(&kit_said(&game, &layout), InputKind::Keys).is_empty());
        // A click off the cards: the mouse's words.
        let off = center(lanes::chart_ship(&layout));
        click(&mut game, &layout, PointerId::MouseLeft, off);
        assert_eq!(game.input, Some(InputKind::Mouse));
        let mouse = if wide { MAP_MOUSE } else { MAP_MOUSE_TALL };
        assert!(drawn(&game, &layout).said.iter().any(|l| l.text == mouse));
        // A tap: the finger's, and no key words anywhere (a tablet in
        // the cabinet says TAP).
        click(&mut game, &layout, PointerId::Touch(1), off);
        assert_eq!(game.input, Some(InputKind::Touch));
        assert!(
            drawn(&game, &layout)
                .said
                .iter()
                .any(|l| l.text == MAP_HELP)
        );
        let misses = check_prompts(&kit_said(&game, &layout), InputKind::Touch);
        assert!(misses.is_empty(), "{misses:?}");
        assert_eq!(game.field.next_node, None, "no click picked");
    }
    // Before any input: the cabinet speaks to a mouse, a phone to a
    // finger.
    let mut game = busy();
    game.input = None;
    assert_eq!(game.map_help(&desktop()), MAP_MOUSE);
    assert_eq!(game.map_help(&portrait()), MAP_HELP);
}

#[test]
fn a_tap_in_the_cabinet_turns_its_calls_to_tap() {
    let layout = desktop();
    let mut game = playing();
    game.handle(Event::Key(Key::Pause), &layout);
    let says = |game: &Game, text: &str| drawn(game, &layout).said.iter().any(|l| l.text == text);
    assert!(says(&game, "CLICK: GO ON"));
    // A tap anywhere resumes; pause again by key, then the words are
    // the finger's.
    click(&mut game, &layout, PointerId::Touch(1), (320, 300));
    game.steps += 100;
    game.handle(Event::Key(Key::Pause), &layout);
    game.input = Some(InputKind::Touch);
    assert!(says(&game, "TAP TO GO ON"));
    // And on a phone a click says CLICK.
    let phone = landscape();
    game.input = Some(InputKind::Mouse);
    assert!(
        drawn(&game, &phone)
            .said
            .iter()
            .any(|l| l.text == "CLICK: GO ON")
    );
}

#[test]
fn the_cursor_stays_lit_on_every_step() {
    for layout in layouts() {
        let mut game = busy();
        let next = game.field.zone_leg() + 1;
        let lane = game.cursor_lane().unwrap();
        let card = lanes::chart_card(&layout, next, lane);
        for step in 0..96 {
            game.steps = step;
            let log = drawn(&game, &layout);
            assert!(
                log.frames.contains(&(card, 2)),
                "step {step}: no cursor rim"
            );
        }
    }
}

#[test]
fn the_chart_hides_the_play_hud_and_keeps_its_words_in_their_cards() {
    for layout in layouts() {
        for game in [busy(), busy_c(), on_map(1, 1, 1, MIDDLE)] {
            let log = drawn(&game, &layout);
            // No play buttons or HUD boxes: ACTIVE, BOMB and CHAIN are
            // not said.
            for word in ["ACTIVE", "BOMB", "CHAIN", "CARGO"] {
                assert!(!log.said.iter().any(|l| l.text == word), "{word}");
            }
            // Every word inside the innermost box round its centre, and
            // no two words overlap.
            for (i, line) in log.said.iter().enumerate() {
                let (cx, cy) = center(line.rect);
                let holder = log
                    .boxes
                    .iter()
                    .filter(|b| within(**b, Rect::new(cx, cy, 1, 1)))
                    .min_by_key(|b| b.w * b.h)
                    .copied()
                    .expect("a box");
                assert!(
                    within(holder, line.rect),
                    "{:?}: {line:?} in {holder:?}",
                    layout.size
                );
                for other in &log.said[i + 1..] {
                    assert!(
                        !overlap(line.rect, other.rect),
                        "{} on {}",
                        line.text,
                        other.text
                    );
                }
            }
        }
    }
}

#[test]
fn a_paused_chart_shows_the_pause_box_and_a_key_goes_on() {
    for layout in layouts() {
        let mut game = busy();
        game.handle(Event::Key(Key::Pause), &layout);
        assert_eq!(game.phase, Phase::Paused);
        let log = drawn(&game, &layout);
        assert!(
            log.said.iter().any(|l| l.text == "PAUSED"),
            "{:?}",
            log.said
        );
        game.handle(Event::Key(Key::Pause), &layout);
        assert_eq!(game.phase, Phase::Playing);
        assert!(matches!(game.field.leg, Leg::Route(_)));
    }
}
