//! Retro8 cast palettes: the enemies, the escort and decoy, the pods
//! and their letters, scrap, the elite and plate marks, the exit
//! beacon.
//!
//! Owner: F2 (cast), `plans/claude/skyfire-retro8.md` phase 1. Each
//! kind is two layers (decision 1): a body in one sub-palette and a
//! part with its own (a canopy, a dome, an eye, gun ports, a ring), at
//! most five colours a small enemy and six a big one, BLACK not
//! counted. Enemies stay off the enemy bullets' hues (MAGENTA, ORCHID,
//! LAVENDER, INDIGO: rule B4) and off gold, which marks a carrier. Each
//! body's mid (the colour it shows most) reaches 3:1 on every dark deck
//! and sky tone, where the black keyline cannot
//! (`game::tests::retro8_cast`).

use sandbox_ui::Rgb;
use sandbox_ui::pixel::Palette;
use sandbox_ui::pixel::palette::*;
use skyfire_core::{Elite, Family, Kind, Pickup};

/// A dart's crimson body; under deuteranopia its RED mid turns a dark
/// blue grey while the sweeper's MINT turns light, so the two stay
/// apart by value as well as by shape.
pub const DART: Palette = [MAROON, RED, SALMON];
/// The dart's engine flame (gold, white hot) and black canopy.
pub const DART_LIT: Palette = [BLACK, GOLD, WHITE];
/// A sweeper's pale toxic saucer: a MINT mid, lighter than the ship's
/// SILVER by 1.58:1 in plain greyscale (a LEAF mid was 1.03:1). Three
/// rules pin it: apart from the ship in grey, 3:1 on every sky and deck
/// tone, and apart from the dart under deuteranopia. No darker master
/// colour meets all three (FOREST is 2.84:1 on MIDNIGHT; TEAL is 39 in
/// hue from the dart under deuteranopia, under 40). A TEAL shade, a
/// WHITE glint.
pub const SWEEPER: Palette = [TEAL, MINT, WHITE];
/// The sweeper's toxic-green glass dome.
pub const SWEEPER_DOME: Palette = [FOREST, LEAF, LIME];
/// A hunter's teal head and fangs (off the bullets' magenta, round
/// sixteen's reserve).
pub const HUNTER: Palette = [SLATE, TEAL, MINT];
/// The hunter's eye: a black socket, scarlet, a gold pupil.
pub const HUNTER_EYE: Palette = [BLACK, SCARLET, GOLD];
/// A gunship's teal hull.
pub const GUNSHIP: Palette = [SLATE, TEAL, MINT];
/// The gunship's ports, flames and muzzles.
pub const GUNSHIP_GUNS: Palette = [RUST, SCARLET, GOLD];
/// A turret's scarlet dome and core.
pub const TURRET: Palette = [RUST, SCARLET, CREAM];
/// The turret's armoured ring and its barrel: gun metal.
pub const TURRET_RING: Palette = [BLACK, GREY, SILVER];
/// A mine layer's copper manta.
pub const LAYER: Palette = [RUST, COPPER, SAND];
/// The layer's bay and the mine glowing in it.
pub const LAYER_BAY: Palette = [BLACK, SCARLET, GOLD];
/// A freighter's brown containers (they turn gold when it carries a
/// pod, like any carrier's body).
pub const FREIGHTER: Palette = [UMBER, BROWN, CREAM];
/// The freighter's grey hull and running lights.
pub const FREIGHTER_HULL: Palette = [BLACK, GREY, SILVER];
/// A stacker's steel spine and tiers.
pub const STACKER: Palette = [SLATE, GREY, SILVER];
/// The stacker's tier lights and lens at rest.
pub const STACKER_LIGHTS: Palette = [BLACK, SCARLET, GOLD];
/// The lights of a stacker leading its stack: scarlet, gold, white
/// hot.
pub const STACKER_LEAD: Palette = [SCARLET, GOLD, WHITE];
/// A waller's beam and pylons: a TEAL mid, 2.27:1 from the ship's
/// SILVER in greyscale (a GREEN mid was 1.41:1) and 3:1 on every
/// ground, a SLATE shade and a LIME light.
pub const WALLER: Palette = [SLATE, TEAL, LIME];
/// The waller's emitters: black bores, silver, a gold charge.
pub const WALLER_GUNS: Palette = [BLACK, SILVER, GOLD];
/// An enemy carrying a pod: its body (first layer) gold.
pub const MARKED: Palette = [UMBER, GOLD, CREAM];
/// An elite's rim outside its keyline: silver, off the bullets' hues.
pub const ELITE_RIM: Rgb = SILVER;
/// A plated heavy's rim along its underside.
pub const PLATE_RIM: Rgb = WHITE;
/// A bit of scrap.
pub const SCRAP: Palette = [RUST, SAND, WHITE];
/// The escort drone: the ship's colours.
pub const DRONE: Palette = [BLUE, SILVER, WHITE];
/// The decoy: a gold outline.
pub const DECOY: Palette = [BROWN, GOLD, WHITE];
/// The gun pods by family, the S and B pods.
pub const POD_FAN: Palette = [UMBER, GOLD, CREAM];
pub const POD_RAY: Palette = [NAVY, BLUE, SKY];
pub const POD_HOUND: Palette = [SLATE, SILVER, WHITE];
pub const POD_SHIELD: Palette = [NAVY, SKY, WHITE];
pub const POD_BOMB: Palette = [UMBER, BRONZE, SAND];
/// A pod's letter: dark on its light face.
pub const LETTER: Palette = [BLACK, BLACK, BLACK];
/// The dock's exit beacon.
pub const BEACON: Palette = [FOREST, GREEN, LIME];

/// An enemy's body palette by kind (its first layer).
pub fn enemy(kind: Kind) -> Palette {
    match kind {
        Kind::Dart => DART,
        Kind::Sweeper => SWEEPER,
        Kind::Hunter => HUNTER,
        Kind::Gunship => GUNSHIP,
        Kind::Turret => TURRET,
        Kind::Freighter => FREIGHTER,
        Kind::Layer => LAYER,
        Kind::Stacker => STACKER,
        Kind::Waller => WALLER,
    }
}

/// An enemy's part palette by kind (its second layer).
pub fn part(kind: Kind) -> Palette {
    match kind {
        Kind::Dart => DART_LIT,
        Kind::Sweeper => SWEEPER_DOME,
        Kind::Hunter => HUNTER_EYE,
        Kind::Gunship => GUNSHIP_GUNS,
        Kind::Turret => TURRET_RING,
        Kind::Freighter => FREIGHTER_HULL,
        Kind::Layer => LAYER_BAY,
        Kind::Stacker => STACKER_LIGHTS,
        Kind::Waller => WALLER_GUNS,
    }
}

/// A pickup's pod palette.
pub fn pod(item: Pickup) -> Palette {
    match item {
        Pickup::Gun(Family::Fan) => POD_FAN,
        Pickup::Gun(Family::Ray) => POD_RAY,
        Pickup::Gun(Family::Hound) => POD_HOUND,
        Pickup::Shield => POD_SHIELD,
        Pickup::Bomb => POD_BOMB,
        Pickup::Scrap => SCRAP,
    }
}

/// An item cradle's palette by its item's quality (1 to 3): grey dish,
/// its lights blue, gold or salmon.
pub const fn cradle(quality: u8) -> Palette {
    let light = match quality {
        0 | 1 => SKY,
        2 => GOLD,
        _ => SALMON,
    };
    [SLATE, GREY, light]
}

/// An elite's pip: silver for armour, blue for a ward, red for a
/// gunner (each pip also has its own shape).
pub const fn elite(elite: Elite) -> Palette {
    match elite {
        Elite::Armoured => [SLATE, SILVER, WHITE],
        Elite::Shielded => [NAVY, SKY, WHITE],
        Elite::Gunner => [MAROON, RED, SALMON],
    }
}

/// The pairs the player must tell apart at a glance, in plain greyscale
/// (`cvd::check_grey_pairs`, at least `GREY_APART` 1.5:1): the ship's
/// SILVER plate against each enemy's body mid (what it shows most),
/// and against an enemy pellet's rim and core, the mine's body. The
/// pellet's ORCHID body (1.22:1) is left out: the pellet is read by its
/// white core and its black keyline (rules B2 and B3). A carrier's gold
/// body ([`MARKED`], 1.07:1) is left out too, for now: it is a known
/// gap (`plans/claude/2026-12-13-pc-look-plan.md`), read by its shape.
pub fn grey_pairs() -> Vec<(&'static str, Rgb, &'static str, Rgb)> {
    use super::field::{HULL, MINE, PELLET};
    let ship = HULL[1];
    let kinds = [
        ("dart", Kind::Dart),
        ("sweeper", Kind::Sweeper),
        ("hunter", Kind::Hunter),
        ("gunship", Kind::Gunship),
        ("turret", Kind::Turret),
        ("freighter", Kind::Freighter),
        ("layer", Kind::Layer),
        ("stacker", Kind::Stacker),
        ("waller", Kind::Waller),
    ];
    let mut pairs: Vec<_> = kinds
        .into_iter()
        .map(|(name, kind)| ("ship", ship, name, enemy(kind)[1]))
        .collect();
    pairs.push(("ship", ship, "pellet rim", PELLET[0]));
    pairs.push(("ship", ship, "pellet core", PELLET[2]));
    pairs.push(("ship", ship, "mine", MINE[1]));
    pairs
}
