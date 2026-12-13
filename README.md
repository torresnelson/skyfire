# Skyfire

An endless vertical scrolling shooter in deep space, in a retro 8-bit
cartridge style, written in Rust with bevy. It runs on the desktop and in
the browser, phones included:
https://torresnelson.github.io/skyfire/

![Skyfire: a wave of elites over a station](web/shots/skyfire-1.png)

Skyfire started in https://github.com/torresnelson/rustgame, a collection
of small 8-bit games. Its shared crates (`sandbox-ui`, `pixelfont`,
`sfx`, `touch`) are a copy taken from there and now evolve separately.

## How it plays

Fly a small fighter down into the deep sky, zone by zone, with no last
zone. Shoot down the waves, wardens and elites, pick up gun pods (the FAN,
the RAY and the HOUND), shields and bombs, and break each zone boss in
three phases for item pods that change your gun for the run. A zone is
four legs picked on a lane map: fights, nests of elites, and docks with
treasure, a shop or a repair yard. Kills build a CHAIN that multiplies the
score.

The DANGER meter reads 0 to 10 as the zone, the leg and time in combat
raise it (green to 3, gold to 6, scarlet to 10). Past that the sky brings
new rules instead, and the meter adds a level as each comes, at zones 3, 5,
7, 9, 11 and 13, up to 16 in magenta.

After each zone boss the ship reaches a GATE: take a boon, then BANK the
score and end the run as a clear, or DIVE deeper for a bigger multiplier.
From gate 3 every dive takes a FRACTURE card that multiplies the score and
hardens the sky. CADET is a gentler training run, SETUP's ASSIST rows slow
the enemy world, and DAILY flies one seeded run a day. Between runs the
fighter waits in a carrier's HANGAR with medals, a log of bests and the
armory.

Sound effects and chip music are synthesised in code; all art is drawn in
code. The design records are in `plans/claude/` (start with
`skyfire-endless-design.md` and `skyfire-retro8.md`).

## Controls

- Keyboard: arrows or WASD fly, space or J fires (hold for auto-fire), B
  or K drops a bomb, L or E fires the charged active. Enter or space
  starts, P pauses, M turns the sound off and on, N steps the music down
  (3, 2, 1, OFF), F toggles full screen where the page offers it. Esc
  quits on the desktop and pauses in the browser.
- Touch: drag anywhere to fly; the fighter follows the finger's motion
  and fires while the finger is down. BOMB and ACTIVE sit under the field
  upright and right of it sideways. Taps pick nodes on the lane map, boons
  and BANK or DIVE at the gate, and the hangar's bays.
- On the lane map left and right pick a node, fire or enter takes it. At
  the gate up and down pick a boon, then left and right pick BANK or DIVE.

## Run

Bevy needs some native libraries. On NixOS `shell.nix` provides them, the
pinned toolchain (`rust-toolchain.toml`, with the `wasm32-unknown-unknown`
target) and the browser build tools:

    nix-shell
    cargo run -p skyfire             # add -- --portrait for the upright layout
    cargo test --workspace

On Debian or Ubuntu, install them with rustup and:

    sudo apt install pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev

The first build compiles bevy and takes several minutes.

## Browser build

    cargo xtask build-web            # the game page into site/
    python3 -m http.server -d site   # then open http://localhost:8000

`site/index.html` is the game page (from `web/game.html`, with a loading
screen), next to `game.js` and `game_bg.wasm`; every path is relative, so
the site works under `/skyfire/` on GitHub Pages. It needs
`wasm-bindgen-cli` at the version of `wasm-bindgen` in `Cargo.lock`
(0.2.130) and, optionally, `wasm-opt` from binaryen for a smaller
download; `nix-shell` has both.

## Layout

```
crates/skyfire-core  game rules: waves, items, bosses, zones, gates, saves (no bevy)
crates/sandbox-ui    shared bevy layer: pixel canvas, display, pointers,
                     orientation, saves, widgets, pixel-art toolkit,
                     sound and music playback, page bridge
crates/sfx           8-bit sound effects and chip music synthesised in code
crates/pixelfont     5x7 bitmap font
crates/touch         buttons, gestures, canvas fitting
games/skyfire        the bevy app: input, layouts, drawing, sounds, music
web/                 game page template, README screenshots (shots/, refreshed by shots.sh)
xtask/               build tasks (`cargo xtask`, aliased in .cargo/config.toml)
plans/claude/        design plans, summaries and reviews
```

The rules crate does not depend on bevy and carries most of the tests.

## Checks

Every pull request and push to `master` runs `.github/workflows/ci.yml`;
every push to `master` that passes it runs `.github/workflows/pages.yml`,
which publishes the site. The same steps locally:

    cargo fmt --all --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --document-private-items
    cargo build --workspace --exclude xtask --target wasm32-unknown-unknown

`.claude/skills/skyfire-checks/scripts/checks.sh` runs them all inside
`nix-shell`.
