//! The route chart (`plans/claude/ui/2026-12-13-lane-map-options.md`,
//! option A): between legs the whole canvas shows the zone. Every node
//! is a card with its name, its danger (or NO FIGHT) and what it pays;
//! the zone boss closes the chart; the SHIP strip shows what the pick
//! rests on (lives, shield, bombs, scrap, gun, score) and the NEXT strip
//! the stop under the cursor in full, what it leads to and how to pick
//! in the words of the input in use. Wide canvases (the cabinet, a
//! phone held sideways) read left to right, upright ones bottom to top.
//! Places are in `game::lanes`.
//!
//! The cursor is steady (a gold rim, no blink): a choice never looks
//! unpicked. A pointer hovering a card moves the cursor there
//! (`Event::Hover`); a click or tap on it flies it.

use super::map::{
    BEACON_MARK_GAP, BEACON_REWARD, Champion, Link, MAP_HELP, MAP_KEYS, MAP_KEYS_TALL, MAP_MOUSE,
    MAP_MOUSE_TALL, Stop,
};
use super::*;
use crate::game::lanes::{self, chart_wide};
use sandbox_ui::InputKind;
use skyfire_core::items::{MARKET_PRICE, PRICES, SERVICE_PRICE};
use skyfire_core::route::{LANES, MIDDLE};
use skyfire_core::zone::Rung;
use skyfire_core::{CHAMPION_PODS, Field, RESTOCK_XS, SHOP_XS, ZONE_BOSS_PODS};

/// What a stop pays, from the core's rules (`skyfire-core`'s `lib.rs`):
/// a fight's boss leaves two pods, three on a hard node, one to take
/// (`Field::boss_pods`, `offer_pods`); a nest's are quality 3 while the
/// pool holds any (`roll_boss_pods`); a treasure dock and a derelict
/// offer a pair, one to take, from the cargo and the cursed pools; a
/// shop shelves three items (four restocked) and a refit, each bought
/// apart; a repair yard offers the two refits, one to take
/// (`Field::dock`); the zone boss leaves `ZONE_BOSS_PODS`, a champion
/// `CHAMPION_PODS` more.
///
/// The card's words (at most 11 letters: they fit a sideways phone's
/// card at scale 1).
pub fn pay_short(field: &Field, node: Node) -> String {
    match node {
        Node::Normal | Node::Beacon => "1 OF 2 PODS".into(),
        Node::Hard => "1 OF 3 PODS".into(),
        Node::Nest => "1 OF 2 RARE".into(),
        Node::Treasure => "1 OF 2 FREE".into(),
        Node::Derelict => "CURSED PAIR".into(),
        Node::Shop => format!("BUY {} ITEMS", shelves(field)),
        Node::Repair => "SHIELD/BOMB".into(),
        Node::Boss => format!("1 OF {} PODS", boss_pods(field)),
    }
}

/// The NEXT strip's two lines: what the stop is, then what it pays.
pub fn pay_long(field: &Field, node: Node) -> [String; 2] {
    let price = |full: u32| {
        if field.stats.market {
            full * MARKET_PRICE.0 / MARKET_PRICE.1
        } else {
            full
        }
    };
    match node {
        Node::Normal => ["A FIGHT".into(), "ITS BOSS LEAVES 2 PODS: TAKE 1".into()],
        Node::Beacon => ["A FIGHT".into(), "ITS BOSS LEAVES 2 PODS: TAKE 1".into()],
        Node::Hard => [
            "A HARDER FIGHT".into(),
            "ITS BOSS LEAVES 3 PODS: TAKE 1".into(),
        ],
        Node::Nest => [
            "A HARDER FIGHT, MORE ELITES".into(),
            "ITS BOSS LEAVES 2 RARE PODS: TAKE 1".into(),
        ],
        Node::Treasure => ["NO FIGHT".into(), "2 FREE PODS: TAKE 1".into()],
        Node::Derelict => ["NO FIGHT".into(), "2 CURSED PODS: TAKE 1".into()],
        Node::Shop => [
            "NO FIGHT: SPEND SCRAP".into(),
            format!(
                "{} ITEMS {}-{}, A REFIT {}",
                shelves(field),
                price(PRICES[0]),
                price(PRICES[2]),
                price(SERVICE_PRICE),
            ),
        ],
        Node::Repair => [
            "NO FIGHT".into(),
            "SHIELD REFIT OR BOMB REFILL: TAKE 1".into(),
        ],
        Node::Boss => [
            "THE ZONE BOSS".into(),
            format!("IT LEAVES {} PODS: TAKE 1", boss_pods(field)),
        ],
    }
}

/// The items the next shop shelves (`SHOP_XS`, `RESTOCK_XS`: the last
/// place holds the refit).
fn shelves(field: &Field) -> usize {
    if field.restock {
        RESTOCK_XS.len() - 1
    } else {
        SHOP_XS.len() - 1
    }
}

/// The pods the zone boss leaves, a champion's more once the beacon is
/// lit.
fn boss_pods(field: &Field) -> u32 {
    ZONE_BOSS_PODS + if field.beacon_lit() { CHAMPION_PODS } else { 0 }
}

/// A card's look.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Card {
    /// The next leg's, open: a full panel; `lit` under the cursor.
    Choice { lit: bool },
    /// The next leg's while the map arms: dim.
    Arming,
    /// Reachable later: a blue frame.
    Ahead,
    /// Flown: a slate frame, the ship on the last one.
    Flown { here: bool },
    /// No way left to it: a dusk frame, all dim.
    Cut,
}

impl Card {
    fn dim(self) -> bool {
        matches!(self, Card::Arming | Card::Flown { .. } | Card::Cut)
    }
}

/// A plain card frame (Ahead, Flown, Cut): black, one line; noted as a
/// box for the text tests.
fn frame(canvas: &mut Canvas, rect: Rect, rim: Rgb) {
    canvas.fill_rect(rect, master::BLACK);
    canvas.outline(rect, rim, 1);
    #[cfg(test)]
    log::with(|log| {
        log.boxes.push(rect);
        log.frames.push((rect, 1));
    });
}

/// A line from `a` to `b`, `look`'s width and colour (dotted when cut
/// off, so the plan reads without colour), clipped to `area`.
fn link(canvas: &mut Canvas, a: (i32, i32), b: (i32, i32), look: Link, area: Rect) {
    let (width, color) = look.look();
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = dx.abs().max(dy.abs()).max(1);
    for i in 0..=n {
        if look == Link::Off && i % 4 >= 2 {
            continue;
        }
        let (x, y) = (a.0 + dx * i / n, a.1 + dy * i / n);
        let dot = Rect::new(x - width / 2, y - width / 2, width, width);
        fill(canvas, dot, area, color);
        #[cfg(test)]
        log::with(|log| log.links.push(dot));
    }
}

impl Game {
    /// The route chart is up: the map between legs, in play or paused.
    pub fn chart_shown(&self) -> bool {
        matches!(self.phase, Phase::Playing | Phase::Paused)
            && matches!(self.field.leg, Leg::Route(_))
    }

    /// The input the chart's words are for: the last one used, or the
    /// layout's own before any (a mouse in the cabinet, a finger on a
    /// phone).
    pub fn input_for(&self, layout: &Layout) -> InputKind {
        self.input.unwrap_or(if layout.cabinet {
            InputKind::Mouse
        } else {
            InputKind::Touch
        })
    }

    /// Whether calls to act say CLICK (`cabinet::call`): after a click,
    /// yes; after a tap, no (a tablet in the cabinet says TAP); with
    /// keys or before any input, as the layout does (CLICK in the
    /// cabinet).
    pub fn click_words(&self, layout: &Layout) -> bool {
        match self.input {
            Some(InputKind::Mouse) => true,
            Some(InputKind::Touch) => false,
            Some(InputKind::Keys) | None => layout.cabinet,
        }
    }

    /// The chart's help line, in the words of the input in use.
    pub fn map_help(&self, layout: &Layout) -> &'static str {
        let wide = chart_wide(layout);
        match (self.input_for(layout), wide) {
            (InputKind::Touch, _) => MAP_HELP,
            (InputKind::Mouse, true) => MAP_MOUSE,
            (InputKind::Mouse, false) => MAP_MOUSE_TALL,
            (InputKind::Keys, true) => MAP_KEYS,
            (InputKind::Keys, false) => MAP_KEYS_TALL,
        }
    }

    /// The danger a fight at `leg` of this zone flies at (as the meter
    /// shows it); `None` for a dock.
    pub fn stop_danger(&self, leg: u32, node: Node) -> Option<u32> {
        let field = &self.field;
        let stage = (field.stage + leg).saturating_sub(field.zone_leg()).max(1);
        node.fights().then(|| field.shown_base_for(stage, node))
    }

    /// The route chart over the whole canvas.
    pub(super) fn draw_route_chart(&self, canvas: &mut Canvas, layout: &Layout) {
        let Leg::Route(shown) = self.field.leg else {
            return;
        };
        let open = shown >= ROUTE_WAIT;
        let panel = lanes::chart_panel(layout);
        draw_box(canvas, panel, None);
        self.draw_chart_header(canvas, layout);
        let stops = self.stops();
        let cursor = self.cursor_lane().filter(|_| open);
        self.draw_chart_links(canvas, layout, &stops, cursor, panel);
        let map = &self.field.map;
        let at = self.field.zone_leg();
        for leg in 1..ZONE_LEGS {
            for (lane, &stop) in stops[leg as usize - 1].iter().enumerate() {
                let (Some(node), Some(stop)) = (map.node(leg, lane), stop) else {
                    continue;
                };
                let card = match stop {
                    Stop::Choice if !open => Card::Arming,
                    Stop::Choice => Card::Choice {
                        lit: cursor == Some(lane),
                    },
                    Stop::Ahead => Card::Ahead,
                    Stop::Flown => Card::Flown {
                        here: leg == at && lane == self.field.lane,
                    },
                    Stop::Cut => Card::Cut,
                };
                let rect = lanes::chart_card(layout, leg, lane);
                self.draw_card(canvas, layout, rect, (leg, node), card);
            }
        }
        let champion = self.map_champion(&stops, cursor);
        self.draw_chart_boss(canvas, layout, champion);
        self.draw_chart_ship(canvas, layout);
        self.draw_chart_next(canvas, layout, cursor, open);
        let color = if open { WHITE } else { DIM };
        let help = self.map_help(layout);
        centered(canvas, help, lanes::chart_help(layout), color, 2);
    }

    /// The zone, the gate it ends at (and its rung), the multiplier; wide,
    /// the legs' names over their columns.
    fn draw_chart_header(&self, canvas: &mut Canvas, layout: &Layout) {
        let (w, _) = layout.size;
        let zone = self.field.zone();
        let y = lanes::HEADER_Y;
        let left = label(canvas, &format!("ZONE {zone}"), (12, y), GOLD, 2);
        let mul = self.field.multiplier_label();
        let right = label_right(canvas, &mul, (w - 12, y), GREEN, 2);
        // Upright the rung's name goes on the boss card: the header
        // holds only the gate.
        let (gate, color) = match Rung::at(zone) {
            Some(rung) if chart_wide(layout) => {
                (format!("GATE {zone} {}", rung.label()), master::ORCHID)
            }
            Some(_) => (format!("GATE {zone}"), master::ORCHID),
            None => (format!("GATE {zone}"), WHITE),
        };
        let room = right.x - (left.x + left.w) - 16;
        let size = fit(&gate, room, Small::MapNode);
        centered(canvas, &gate, (w / 2, y + 7), color, size);
        if !chart_wide(layout) {
            return;
        }
        let next = self.field.zone_leg() + 1;
        for leg in 1..ZONE_LEGS {
            let card = lanes::chart_card(layout, leg, 0);
            let color = if leg == next { GOLD } else { DIM };
            let name = format!("LEG {}", lanes::leg_letter(leg));
            let at = (card.x + card.w / 2, lanes::LEG_NAME_Y + 3);
            centered(canvas, &name, at, color, Small::MapNode);
        }
    }

    /// Every link of the zone, under the cards.
    fn draw_chart_links(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        stops: &[[Option<Stop>; LANES]],
        cursor: Option<usize>,
        area: Rect,
    ) {
        let map = &self.field.map;
        for leg in 1..ZONE_LEGS {
            for from in 0..LANES {
                for to in 0..LANES {
                    if !map.links[leg as usize - 1][from][to] {
                        continue;
                    }
                    let look = match self.link(leg, from, to, stops, cursor) {
                        // A stop that leads on still leads to the boss.
                        Link::Off
                            if leg + 1 == ZONE_LEGS
                                && matches!(
                                    stops[leg as usize - 1][from],
                                    Some(Stop::Choice | Stop::Ahead)
                                ) =>
                        {
                            if cursor == Some(from) && self.field.zone_leg() + 1 == leg {
                                Link::Lit
                            } else {
                                Link::Open
                            }
                        }
                        look => look,
                    };
                    let (a, b) = lanes::link_ends(layout, leg, from, to);
                    link(canvas, a, b, look, area);
                }
            }
        }
    }

    /// One node's card: its name, icon, danger (or NO FIGHT) and pay.
    fn draw_card(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        rect: Rect,
        (leg, node): (u32, Node),
        card: Card,
    ) {
        let area = lanes::chart_panel(layout);
        match card {
            Card::Choice { .. } | Card::Arming => draw_box(canvas, rect, None),
            Card::Ahead => frame(canvas, rect, BOX_BLUE),
            Card::Flown { .. } => frame(canvas, rect, master::SLATE),
            Card::Cut => frame(canvas, rect, master::DUSK),
        }
        if card == (Card::Choice { lit: true }) {
            // The cursor: a steady gold rim.
            canvas.outline(rect, GOLD, 2);
            #[cfg(test)]
            log::with(|log| log.frames.push((rect, 2)));
        }
        let dim = card.dim();
        let name_color = match card {
            Card::Choice { lit: true } => GOLD,
            _ if dim => DIM,
            _ => WHITE,
        };
        let wide = chart_wide(layout);
        let icon_at = if wide {
            (rect.x + 5, rect.y + 20)
        } else {
            (rect.x + 4, rect.y + 4)
        };
        if dim {
            let rim = if card == Card::Cut {
                master::DUSK
            } else {
                master::SLATE
            };
            scene::silhouette(canvas, node_icon(node), icon_at, (rim, 2), area);
        } else {
            let inks = palette::node(node);
            scene::art_at(canvas, node_icon(node), icon_at, (&inks, 2, true), area);
        }
        let right = rect.x + rect.w - 6;
        let flown = matches!(card, Card::Flown { .. });
        let pay = if flown {
            "FLOWN".to_string()
        } else {
            pay_short(&self.field, node)
        };
        let pay_color = if dim { DIM } else { GOLD };
        if wide {
            let size = fit(node.name(), rect.w - 12, Small::MapNode);
            label(
                canvas,
                node.name(),
                (rect.x + 6, rect.y + 5),
                name_color,
                size,
            );
            if !flown {
                self.draw_card_danger(canvas, (right, rect.y + 22), (leg, node), dim, wide);
            }
            label_right(
                canvas,
                &pay,
                (right, rect.y + 41),
                pay_color,
                Small::MapNode,
            );
        } else {
            let (x, _) = center(rect);
            let name = node.name();
            centered(canvas, name, (x, rect.y + 43), name_color, Small::MapNode);
            if !flown {
                self.draw_card_danger(canvas, (right + 1, rect.y + 6), (leg, node), dim, wide);
            }
            centered(canvas, &pay, (x, rect.y + 53), pay_color, Small::MapNode);
        }
        if let Card::Flown { here: true } = card {
            let at = if wide {
                (right - 16, rect.y + 20)
            } else {
                (right - 15, rect.y + 6)
            };
            scene::fighter(canvas, at, (1, None, None), area);
        }
        if node == Node::Beacon && matches!(card, Card::Choice { .. } | Card::Arming | Card::Ahead)
        {
            // The champion mark, as over the boss it lights.
            let (mw, _) = plate::MARK_SIZE;
            let at = if wide {
                (right - mw, rect.y + 6)
            } else {
                (right - mw + 1, rect.y + 24)
            };
            plate::draw_champion_mark(canvas, at, (self.map_tint(), 1, dim), area);
        }
    }

    /// A fight's danger on its card, right-aligned at `at`: the level at
    /// scale 2 in its colour, `DANGER` before it when wide; a dock's NO
    /// FIGHT.
    fn draw_card_danger(
        &self,
        canvas: &mut Canvas,
        at: (i32, i32),
        (leg, node): (u32, Node),
        dim: bool,
        wide: bool,
    ) {
        match self.stop_danger(leg, node) {
            Some(d) => {
                let color = if dim { DIM } else { danger_color(d) };
                let digits = label_right(canvas, &d.to_string(), at, color, 2);
                if wide {
                    let word = (digits.x - 4, at.1 + 4);
                    label_right(canvas, "DANGER", word, DIM, Small::MapNode);
                }
            }
            None => {
                let color = if dim { DIM } else { master::SKY };
                if wide {
                    label_right(canvas, "NO FIGHT", (at.0, at.1 + 4), color, Small::MapNode);
                } else {
                    label_right(canvas, "NO", (at.0, at.1 + 1), color, Small::MapNode);
                    label_right(canvas, "FIGHT", (at.0, at.1 + 10), color, Small::MapNode);
                }
            }
        }
    }

    /// The zone boss's card: the champion mark and word when one will or
    /// may come, its icon, name, danger and pods, the gate it guards.
    fn draw_chart_boss(&self, canvas: &mut Canvas, layout: &Layout, champion: Option<Champion>) {
        let rect = lanes::chart_boss(layout);
        let area = lanes::chart_panel(layout);
        frame(canvas, rect, master::ORCHID);
        let field = &self.field;
        let zone = field.zone();
        let name = field.map.boss.label(zone);
        let d = self.stop_danger(ZONE_LEGS, Node::Boss).unwrap_or(0);
        let pods = pay_short(field, Node::Boss);
        let gate = format!("GATE {zone}");
        let (x, _) = center(rect);
        let champion_row = |canvas: &mut Canvas, (left, y): (i32, i32), centred: bool| {
            let Some(champion) = champion else {
                return;
            };
            let dim = champion == Champion::May;
            let word = plate::CHAMPION_WORD;
            let (w, h) = text15::size_on(canvas, word);
            let (mw, mh) = plate::MARK_SIZE;
            let left = if centred {
                left - (mw + BEACON_MARK_GAP + w) / 2
            } else {
                left
            };
            let mark = (self.map_tint(), 1, dim);
            plate::draw_champion_mark(canvas, (left, y - mh / 2), mark, area);
            let color = if dim { DIM } else { master::SALMON };
            let at = (left + mw + BEACON_MARK_GAP, y - h / 2);
            text15::label(canvas, word, at, color, area);
        };
        let inks = palette::node(Node::Boss);
        if chart_wide(layout) {
            champion_row(canvas, (x, rect.y + 12), true);
            let icon = (x - 16, rect.y + 24);
            scene::art_at(canvas, node_icon(Node::Boss), icon, (&inks, 2, true), area);
            let size = fit(name, rect.w - 12, Small::MapNode);
            centered(canvas, name, (x, rect.y + 70), master::ORCHID, size);
            centered(canvas, "DANGER", (x, rect.y + 88), DIM, Small::MapNode);
            centered(
                canvas,
                &d.to_string(),
                (x, rect.y + 102),
                danger_color(d),
                2,
            );
            centered(canvas, &pods, (x, rect.y + 122), GOLD, Small::MapNode);
            centered(
                canvas,
                "THEN",
                (x, rect.y + rect.h - 34),
                DIM,
                Small::MapNode,
            );
            centered(canvas, &gate, (x, rect.y + rect.h - 18), WHITE, 2);
        } else {
            let icon = (rect.x + 8, rect.y + 34);
            scene::art_at(canvas, node_icon(Node::Boss), icon, (&inks, 2, true), area);
            let left = rect.x + 48;
            let room = rect.x + rect.w - 6 - left;
            let size = fit(name, room, Small::MapNode);
            label(canvas, name, (left, rect.y + 8), master::ORCHID, size);
            let digits = label(
                canvas,
                &d.to_string(),
                (left + 40, rect.y + 26),
                danger_color(d),
                2,
            );
            label(canvas, "DANGER", (left, digits.y + 4), DIM, Small::MapNode);
            label(canvas, &pods, (left, rect.y + 46), GOLD, Small::MapNode);
            champion_row(canvas, (left, rect.y + 64), false);
            let (line, color) = match Rung::at(zone) {
                Some(rung) => (rung.label(), master::ORCHID),
                None => (format!("THEN {gate}"), WHITE),
            };
            label(canvas, &line, (left, rect.y + 80), color, Small::MapNode);
        }
    }

    /// The SHIP strip: what a pick rests on.
    fn draw_chart_ship(&self, canvas: &mut Canvas, layout: &Layout) {
        let rect = lanes::chart_ship(layout);
        draw_box(canvas, rect, Some("SHIP"));
        let field = &self.field;
        let shield = if field.ship.shield { "ON" } else { "NONE" };
        let shield_color = if field.ship.shield {
            GREEN
        } else {
            master::SALMON
        };
        let gun = format!("{} {}", field.ship.family.name(), field.ship.level);
        let rows: [(&str, String, Rgb); 6] = [
            ("LIVES", field.lives.to_string(), WHITE),
            ("SHIELD", shield.to_string(), shield_color),
            (
                "BOMBS",
                format!("{}/{}", field.bombs, field.stats.bombs_max),
                WHITE,
            ),
            ("SCRAP", field.scrap.to_string(), GOLD),
            ("GUN", gun, palette::gun_text(field.ship.family)),
            ("SCORE", field.score.to_string(), WHITE),
        ];
        if chart_wide(layout) {
            let column = (rect.w - 16) / 2;
            for (i, (name, value, color)) in rows.iter().enumerate() {
                let x = rect.x + 8 + (i as i32 % 2) * column;
                let y = rect.y + 8 + (i as i32 / 2) * 30;
                label(canvas, name, (x, y), DIM, Small::Label);
                let size = fit(value, column - 4, Small::Overflow);
                label(canvas, value, (x, y + 10), *color, size);
            }
        } else {
            // Two rows of name and value pairs, scale 1.
            for (row, items) in [&rows[0..3], &rows[3..6]].iter().enumerate() {
                let mut x = rect.x + 8;
                let y = rect.y + 9 + row as i32 * 13;
                for (name, value, color) in items.iter() {
                    let r = label(canvas, name, (x, y), DIM, Small::Label);
                    let v = label(canvas, value, (r.x + r.w + 4, y), *color, Small::MapNode);
                    x = v.x + v.w + 10;
                }
            }
        }
    }

    /// The NEXT strip: the stop under the cursor in full, the leg after
    /// it, and (a beacon) the champion's pay.
    fn draw_chart_next(
        &self,
        canvas: &mut Canvas,
        layout: &Layout,
        cursor: Option<usize>,
        open: bool,
    ) {
        let rect = lanes::chart_next(layout);
        let field = &self.field;
        let leg = field.zone_leg() + 1;
        let title = format!("NEXT: LEG {}", lanes::leg_letter(leg));
        draw_box(canvas, rect, Some(&title));
        let area = lanes::chart_panel(layout);
        let lane = cursor.or_else(|| self.cursor_lane());
        let Some(node) = lane.and_then(|lane| field.map.node(leg, lane)) else {
            return;
        };
        let lane = lane.unwrap_or(MIDDLE);
        let (head, plain, gold) = if open {
            (GOLD, WHITE, GOLD)
        } else {
            (DIM, DIM, DIM)
        };
        let wide = chart_wide(layout);
        let right = rect.x + rect.w - 10;
        let left = if wide {
            if open {
                let inks = palette::node(node);
                let at = (rect.x + 8, rect.y + 10);
                scene::art_at(canvas, node_icon(node), at, (&inks, 2, true), area);
            }
            rect.x + 48
        } else {
            rect.x + 8
        };
        let top = rect.y + 8;
        label(canvas, node.name(), (left, top), head, 2);
        match self.stop_danger(leg, node) {
            Some(d) => {
                let color = if open { danger_color(d) } else { DIM };
                let digits = label_right(canvas, &d.to_string(), (right, top), color, 2);
                label_right(
                    canvas,
                    "DANGER",
                    (digits.x - 4, top + 4),
                    DIM,
                    Small::MapNode,
                );
            }
            None => {
                let color = if open { master::SKY } else { DIM };
                label_right(canvas, "NO FIGHT", (right, top + 4), color, Small::MapNode);
            }
        }
        let [what, pays] = pay_long(field, node);
        let line = |i: i32| (left, rect.y + 28 + 12 * i);
        label(canvas, &what, line(0), plain, Small::MapNode);
        if node == Node::Beacon {
            // The beacon's pay, led by the champion mark: the risk is the
            // crowned boss at the chart's end, the pay is here.
            let (mw, mh) = plate::MARK_SIZE;
            let (x, y) = line(1);
            let (_, h) = text15::size_on(canvas, BEACON_REWARD);
            let mark = (self.map_tint(), 1, !open);
            plate::draw_champion_mark(canvas, (x, y + 3 - mh / 2), mark, area);
            let at = (x + mw + BEACON_MARK_GAP, y + 3 - h / 2);
            text15::label(canvas, BEACON_REWARD, at, gold, area);
        } else {
            label(canvas, &pays, line(1), gold, Small::MapNode);
        }
        let then: Vec<&str> = if leg + 1 >= ZONE_LEGS {
            vec![field.map.boss.label(field.zone())]
        } else {
            field
                .map
                .next(leg, lane)
                .into_iter()
                .map(|(_, n)| n.name())
                .collect()
        };
        if !then.is_empty() {
            let text = format!("THEN {}", then.join(" OR "));
            let color = if open { master::SKY } else { DIM };
            label(canvas, &text, line(2), color, Small::MapNode);
        }
    }
}
