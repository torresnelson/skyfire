# Skyfire audio review (music and sound effects), 2026-12-13

Reviewer: `game-music`. This is a review only: no code was changed. The
composer cannot listen, so every claim comes from rendered buffers, the
code and the tests. Anything about feel is left to the human checks at
the end.

## How this was made

- Music: `SKYFIRE_MUSIC_WAVS=<scratch> cargo test -p skyfire --release
  write_the_music print_the_mix -- --ignored` on `master` at 345c9db.
  It wrote 17 loop variants (each also as `-twice` for the seam), 7
  switch montages and 4 jingles. Everything rendered in 357 ms natively
  (9 444 750 samples); the start-up part took 9.1 ms.
- Effects: `sound_probe.sh skyfire`, which writes 63 WAVs and a CSV.
- Analysis: throwaway numpy scripts in the scratchpad (`measure.py`,
  `motif.py`, `switch.py`, `sums2.py`). They measure peak, clipping,
  DC, RMS, the phone share (over 300 Hz), the deep share (under 120 Hz),
  loudness range (0.4 s windows, p95 minus p10), the seam step, the
  loudest 0.1 s phone-band window of each loop against each effect, the
  energy at the motif's pitches, the loudness across tempo switches,
  and the peaks of effects that sound together.
- WAVs: `/tmp/claude-1001/-home-nelson-repos-personal-skyfire/8eefda69-f023-481c-aee5-0ae920b28fe9/scratchpad/audio/music/`
  and `.../scratchpad/audio/sfx/wav/`. The scratchpad may be cleared;
  the commands above write them again.
- Not done: no browser session and no phone, so the platform findings
  below come from reading the code plus the v3 QA report (headless
  Firefox only).

## Cue coverage

| Game state | What plays | Verdict |
|---|---|---|
| Title / hangar (`Phase::Ready`), docks | `title` loop, 8 bars, 120 BPM | Good. Phone share -1.6 dB, the best of any loop |
| Stage waves | `stage` (Acid Drive, zones 1-2), `crosswind` (3-4), `ionstorm` (5-8), `farsignal` (9+); steps 0-5 (120-180 BPM) | Good range of songs; repetition issues below |
| Boss | `boss`, one song for every zone, steps 3-5 | Works; the same song in every zone |
| Hurry-up | The boss goes to step 5 (180) on rage or a low clock | Good. The stage has no timer, so it needs no hurry |
| Warning, salvage, route map, leg clear, gate | Silence (`cues.rs:385`) | A choice; see P8 |
| Boss down | `clear` jingle, 2.0 s | Good |
| FIRST LIGHT | `victory` jingle, 3.0 s | Good, except on DAILY (P2) |
| New best mid-run | `best` jingle, 1.2 s (first pass only) | Good |
| Game over | `over` jingle, 2.93 s, then the title after 180 steps | Good fit (`OVER_JINGLE_STEPS`) |
| **Run banked (NORMAL, DAILY)** | **`bank` till, then the `over` dirge** | **Wrong tone (P2)** |
| Pause | Music held | Good |

## Strengths (measured)

- **The engine is clean.** All 17 loop seams measure 0.0000 against
  nearby steps of 0.098 to 0.18. No music sample clips (the peaks are
  0.225 to 0.246). Bar-line tempo switches stay within their own steps:
  the worst ratio is 0.84 (boss 4 to 5), and the rest are 0.98 to 0.99.
  The renders are deterministic. Loops render progressively, and
  memory is held by zone band.
- **The music adapts properly.** On lap 1 the tempo follows the sky's
  mood. Later laps use a sector arc, and the boss lifts on rage or a
  low clock. The four stage songs each have their own key and mode (E
  phrygian, G dorian, A harmonic minor, D lydian), so a deep run hears
  its journey.
- **The effects carry over the music.** On the phone band, at every
  loop's average: hit +10.2 to +12.8 dB, explosion +11.9 to +14.5,
  playerhit +12.8 to +15.4, warning +16.2 to +18.8, tell, phase and
  nohit +14.9 to +17.8. Against the loudest 0.1 s music window,
  powerup is still +9.6 dB and life +9.8. The round-16+ sounds are
  centred, so less than 3 % of their energy is under 120 Hz.
- **The controls are complete.** M mutes music and effects together. N
  and the pause chip step the music 0 / -6 / -12 dB / OFF, and the
  setting is saved. Pause holds the music. A hidden tab suspends the
  `AudioContext` (`web/game.html:121`). Effects queued while the tab is
  hidden are dropped (`audio.rs:151`).

## Problems, ranked

### P1. Effects that sound together clip, with no limiter (defect)

Effects go straight to the output: a bevy `AudioPlayer` per sound
(`crates/sandbox-ui/src/audio.rs:89-92`) or a buffer source connected to
`destination` (`audio.rs:135-140`). There is no master gain, limiter or
per-frame budget. Core dedupes per kind per step only
(`skyfire-core/src/lib.rs:3117`). Measured aligned sums:

| Same step | Effects alone | Over `boss@5` (ducked if loud) | Offsets that clip |
|---|---|---|---|
| bomb + explosion | 0.79 | 0.90 | 0 / 2083 |
| bomb + explosion + elitedown | **1.18** | **1.29** | **2083 / 2083** |
| bomb + explosion + hit | **1.02** | **1.12** | **2083 / 2083** |
| explosion + hit + powerup | 0.87 | **1.09** | 704 / 2119 |

A bomb on a screen with an elite, or a bomb that hits a boss, always
clips. The test `the_long_boss_s_sounds_never_clip_over_the_boss`
(`music/tests.rs:879`) checks one effect at a time only. **Fix:** a
per-frame budget in `Audio::play`: when the sum of the queued peaks plus
the music's 0.25 is over about 0.95, scale that frame's sounds by a gain.
That needs a gain per play (`PlaybackSettings::with_volume` on the
desktop, a `GainNode` in the browser; both features are already enabled).
Add a test that sums the worst triples.

### P2. A banked run ends on the game-over dirge (defect, tone)

`finish()` pushes `JINGLE_OVER` unless the run is a CADET clear
(`games/skyfire/src/game.rs:3131-3136`). A NORMAL BANK is the endless
mode's deliberate win, yet it plays `bank` (a bright till) and then the
falling E minor `over` line (E5 B4 C5 B4 A4 G4 F#4 E4, `jingles.rs:190`).
DAILY banks itself at FIRST LIGHT on the step after `GateOpen`
(`skyfire-core/src/lib.rs:3815`), so its `victory` jingle should be cut
about two steps later by `over`, because `Music::jingle` fades the
playing one (`sandbox-ui/src/music.rs:1105-1108`). That is inferred
from the code; confirm it with a test. **Fix:** when
`field.banked.is_some()`, keep `victory` (or add a short "banked"
cadence) instead of `over`, and let a new best's `best` through. Pin it
with a test next to `each_jingle_is_queued_once` (`game/tests.rs:3578`).

### P3. The most frequent sound is mostly DC, and dips under the music on a phone (craft)

`shot` (`sounds.rs:83`, about 10 a second) is an uncentred 12.5 % pulse:
**56 % of its energy is under 120 Hz** (DC), and its deep share is 0.75.
The same holds for `scrap`, `pick`, `countdown`, `pause`/`resume`,
`open`/`close`, `nudge`, `charged`, `chainbreak` and `chaindrop` (0.55
to 0.57 under 120 Hz), and `powerup` and `chain2-4` (0.25). Two
consequences:
- On a phone, the shot's phone band (-24.8 dBFS) sits **0.8 to 2.3 dB
  under the loudest 0.1 s music window** of every stage loop
  (crosswind@4 -2.3, ionstorm@3 -1.9). `scrap` sits 2.0 to 3.4 dB under.
  Against the loops' average the shot leads by only +3.4 to +6.0 dB.
- The test `shot - full >= 0.0` (`music/tests.rs:923`) passes on
  inaudible DC. At `boss@5` the margin is +0.3 dB.

**Fix:** build these with `sfx::fx::centred`. Then re-level the shot so
its phone band clears the loudest music windows by about 3 dB (the
peak stays well under 0.45), measure the test on the phone band or with
the DC removed, and update `sounds_checksum`.

### P4. The tune vanishes from the first gear up (craft; flagged in the last review, unchanged)

The hook's gain falls from 0.15 at step 0 to 0.09 and then 0.07, while
the acid rises to 0.22 (`STAGE_GAINS`, `games/skyfire/src/music.rs:540-547`).
Energy at the motif's pitches (E5 B4 A4 D5), bars 7-8 against bars 1-4:
**+7.8 dB at step 0, +3.4 at 1, +1.9 at 2, +1.5 at 3**. The stabs in
bars 5-6 are +1.7, +0.5, 0.0 and +0.5. Lap 2 opens on step 2, so from
about zone 3 the hook is close to inaudible. **Fix:** hold the hook
near 0.12 at every step, and thin or shut the acid's filter under bars
5-8 so the hook has room. Re-run `the_effects_sit_over_every_loop`.

### P5. A rise in danger is quieter than the place it lands in the phrase (craft)

A switch keeps the bar index, so where it lands is chance. A step
change alone is worth +0.3 to +1.7 dB. A switch that lands in the
breakdown or the drop swings much more:

| Montage | Switch | Change (full / phone band) |
|---|---|---|
| `stage-climb` | 22.40 s, a rise into bars 13-14 | **-5.0 / -8.4 dB** |
| `crosswind-arc` | 23.47 s, a lost ship's ease | **+6.6 / +8.8 dB** |
| `ionstorm-deep` | 19.73 s | **+7.8 / +5.1 dB** |

So a rise can sound like the band walking off, and a loss like a lift.
**Fix:** phrase-aware switching, already on the deferred list. Never
land a rise in bars 13-14: jump to bar 15 (the build) or to the next
4-bar line. Let a fall wait for the end of the breakdown.

### P6. Repetition over long runs (taste and craft; needs ears)

- Each leg restarts its song at bar 1 (`MusicLoop` per run sector,
  `cues.rs:262-268`). A leg lasts about 30-45 s against loops of
  21-32 s, so bars 1-4 of the song are heard every leg. Ion Storm spans
  zones 5-8 (about 12 minutes, about 16 legs), and Far Signal covers
  everything from zone 9 on.
- There is one `boss` song for every zone (`cues.rs:382`). It is in B
  flat whatever the zone's key, and it is flat: loudness range 1.0 to
  1.5 dB (0.4 s windows). It still opens at full drive on bar 1.

**Fix (cheap first):** start alternate legs at bar 9 (groove B; the
engine already switches by bar index). Transpose the boss to each band's
key, or give it a second arrangement. Give it a 2-bar intro.

### P7. Half the music's energy is bass a phone cannot play (decision)

Every loop has -2.9 to -4.2 dB of its energy under 120 Hz (40 to 50 %).
The phone share is -5.3 to -7.9 dB, so the phone-band RMS is about
-28 to -30 dBFS. That is by design: `the_bass_is_deep` *requires* at
least -4 dB (`music/tests.rs:546-566`). But it contradicts the house
rule in the `skyfire-music-compose` skill (loops at most -14 dB under
120 Hz). The bass also spends shared headroom (P1). Decide which rule
governs. A browser and phone game probably wants a lighter low end, or
a phone mix.

### P8. The breathers are silent and each leg fades mid-phrase (question)

Warning, salvage, route, clear (3 s) and the gate are silent. Each
leg's loop fades out over 0.5 s (`STOP_SECONDS`, `sandbox-ui/src/music.rs:89`)
wherever it is in the phrase. The gate and the route map are decision
screens with no music under them. Is that silence intended as relief,
or should a quiet layer (the title's) sit there?

### P9. The jingles come from another band (taste)

The jingles are round three's bare square and triangle voices, with no
filter and no echo. They are not trimmed: peaks 0.26 to 0.32 against
0.23 to 0.25 for the loops, though at a similar RMS (-22 dBFS). `clear`
lands in G major straight after the B flat boss. Re-voicing them is
deferred in v3. Whether they fit the acid loops needs ears.

### P10. Small issues

- **The key-moment stingers crowd one colour.** `gate`, `bank`,
  `synergy`, `phase`, `tell`, `surgeend`, `timebonus`, `powerup` and
  `chain2` are all square or pulse, 0.09 to 0.6 s, with spectral
  centroids of 1.71 to 1.91 kHz. Only their contour tells them apart
  (`surgeend` is `bank` without its bell, by design). Human check.
- **Desktop: the title keeps playing in a minimised window.** Skyfire
  holds the music only through the game's pause (`main.rs:258-262`,
  `game.rs:1458`), not on `Focus::hidden` the way the kit's `GameMusic`
  does. Low severity, inferred from the code.
- **iOS silent switch.** `web/game.html` sets no
  `navigator.audioSession.type`. Whether Web Audio obeys the ring
  switch on the target iPhones needs a device check.
- **Docs drift.** The design doc's `## Music` mix tables
  (`plans/claude/skyfire.md`, "Mix") give peak 0.347 and -21.0 dBFS for
  `stage@0`. Measured now: 0.245 and -24.0, after `MUSIC_TRIM_DB` -3
  (`music.rs:132`). The compose skill describes a steampunk band
  (`compose::steam`) that Skyfire does not use.

## Originality

All four stage motifs (E B A B D E; D C D F E C D; A E D C B G# A;
A G# E D C# A), the boss's inversion and the jingles are Skyfire's own
material. I recognise no existing theme in them, and v2's E-F seesaw,
which drifted toward a famous film cue, is gone. Ion Storm's falling
harmonic-minor line is a common shape, so a human should listen for any
resemblance.

## Recommended order

1. P2, the bank jingle: a one-line rule plus a test.
2. P1, the frame budget for effects.
3. P3, centre the old pulse effects and re-level the shot.
4. P4, the hook gain, and P5, phrase-aware rises (one music pass).
5. P6, alternate leg starts and boss variety.
6. P7, decide the bass rule, then fix the skill or the test.

## Human listening checks

1. Bomb a crowded screen with an elite, on headphones and on a phone:
   is the clip audible as harsh crunch (P1)?
2. BANK a NORMAL run at gate 3, and finish a DAILY at FIRST LIGHT: does
   the ending sound like a win or a loss (P2)?
3. Hold fire over `ionstorm-step3.wav` and `crosswind-step4.wav` on a
   phone speaker: is the shot tick lost at the drops (P3)?
4. `stage-step2.wav` bars 5-8 (from 4.2 s): can you hum the motif (P4)?
5. `stage-climb.wav` at 22.4 s and `crosswind-arc.wav` at 23.5 s: does
   the rise feel like a fall, and the ease like a lift (P5)?
6. Play zones 5-8 for 10 minutes: is Ion Storm tiring? Is the boss stale
   by its fourth fight (P6)?
7. Any loop on a phone and on headphones: is the music too thin on the
   phone or too boomy on headphones (P7)?
8. `gate`, `bank`, `synergy` and `surgeend` back to back: can each be
   named blind (P10)?
9. `clear.wav` straight after `boss-step4.wav`: does the change of band
   jar (P9)?
10. The browser on a real phone (Chrome Android, iOS Safari): music
    after the first tap, mute, N steps, a hidden tab, and the ring
    switch.
