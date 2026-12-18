# Drum Pattern Generator - Plan

Forward-looking: what's left to build, in what order, and the decisions
that shouldn't drift. What the app does is [docs/spec.md](docs/spec.md);
how it works is [docs/design.md](docs/design.md); what exists is in
README.

## Product

- **For drummers and learners:** generate a groove, read it, hear it,
  practise it. One screen, metronome-simple.
- **The author is a musician**, not a developer: the spec is his, the
  code is ours. Questions about behaviour go to him through the spec's
  *Open questions*.
- **Android first** (the test phone: Honor LNA-NX1, Android 16, arm64).
  iOS later - nothing Android-only goes into the crates.

## Decisions

Settled; worth not re-litigating without a new reason.

- **Rust core, Tauri 2 shell, Vue 3 + TypeScript UI.** The app only
  plays a pattern - no live input to monitor - so what matters is that
  hits land exactly, which the Rust audio thread does on its own; latency
  only shifts everything equally. The web view is strong at what the
  screen needs (notation, faders, a photo with highlights), and one UI
  covers Android, iOS and desktop. Flutter + flutter_rust_bridge is the
  fallback: the crates don't know the UI, so a switch replaces `app/`
  only. Confirmed by the step 1 spike (2026-11-17): all six checks
  passed on the test phone - see docs/design.md, *Android*.
- **Two layouts, portrait first.** The author wants portrait and
  landscape; portrait is how a phone sits on a stand, so it comes first
  and the layout stays responsive. The mockup is wide only because Figma
  Make previews in a desktop browser.
- **Notation with VexFlow**, not hand-drawn SVG: beams, tuplets, x and
  diamond noteheads, parentheses, hidden staff lines - and drawn at the
  real width, never stretched.
- **12 ticks a quarter note** (48 a bar in 4/4): the smallest grid
  holding 16ths, every triplet and both dotted values (see the spec's
  table). The model carries a time signature: 4/4 first, others later.
- **A kit is data:** each instrument holds 1 or 2 samples (one played
  louder and quieter, or separate normal and ghost - see the spec's
  Sound menu); the format leaves room for more layers. Built-in
  presets are kits shipped with the app; user kits are the same thing
  loaded from files. Synthesized presets (Electro, Hip-hop) are rendered
  into buffers at load, so the engine only ever plays buffers.
- **The generator is shared.** `drum-patterns` is pure so that
  looper-pedal's drum machine (its step 14: a grid of preset grooves,
  variation x strength) can use it as a git dependency.
- **Ideas from the looper, not its code.** Its `Scheduler`/`Voice`
  (sample-exact steps, nothing allocated in the callback), its HAL's
  two-phase open and mock backend, its handover of a loaded buffer to
  the audio thread - rewritten here for a voice pool, a 48-tick grid and
  output only. Factored into a crate both use only once both have
  settled.
- **Build on Windows**, where the phone's adb and the looper's toolchain
  already are.
- **Russian and English labels**, one file each (`app/src/labels/`).
  Settings chooses: the phone's language, English or Russian.

## Ground rules

- No locks, no allocation, no I/O on the audio thread (AGENTS.md).
- Licensed audio stays local: `samples/` is git-ignored, the bundle
  ships only sounds we may ship, and no shared build carries a licensed
  kit. The dev test kit is the user's own SSD5 render
  (`C:\Users\pbobylyov\Music\DP-2000 SSD5 Kit\WAVIMPORT`), loaded on the
  phone through the user-sample feature.
- One small commit per step, reviewed before it lands.

## Open decisions

- **Licence.** MIT for now, as the looper (the user, 2026-11-30); the
  author has a say before the repo goes public. Selling the app (step
  16) may change it.
- **Remote.** A GitHub repo on the personal account, private for now
  (the user, 2026-11-30); public only if the author agrees.

## Roadmap

Ordered. One step at a time, each a commit. Steps 1-11, 14 and 17 are
done: what they built is in README, how it works in
[docs/design.md](docs/design.md), and git keeps their history.

### Next session - start here

1. **0.6.0 is built** (2026-12-17): the user sends it. The author's
   feedback comes when he has some.
2. **Step 17 is done** (2026-12-18): a second code and plan review,
   every finding fixed - among them a tap on a note a raised count had
   placed, which now takes one from the count.
3. Then step 15 (the UI/UX session - every function is in now), from
   the user's ideas there. Steps 12, 13 and 16 come at the end, once
   the app is ready for normal use (the user, 2026-12-17).

Still the user's to say: step 14's tap rules were the agent's choices,
"for the user to check" - they are in docs/design.md (*Notes by hand*).

How to check and build (Windows side, from WSL through
`powershell.exe`): `cargo fmt --all`, `cargo test --workspace`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc
--workspace --no-deps`; `pnpm build` in `app/`; the phone build is the
Developer Mode workaround in README (copy the `.so`, then
`gradlew --no-daemon assembleArm64Debug -x rustBuildArm64Debug`, then
`adb install -r`).

### 15. A UI/UX session

Asked by the user (2026-12-07), once every function is in (after
step 14): the agent studies how the app is used and suggests a
smoother, more convenient UI. No code until the user picks.

| Sub-step | What |
|---|---|
| 15a | **The walk-through:** the main tasks done on the test phone, recorded with screenshots - start a groove, change each part, a kit of one's own, save and open a groove, play along. Each friction a finding: taps, scrolling, what's hidden, what's far from what it changes |
| 15b | **The variants:** for each area, two or three UI ideas, drawn as mockups the user can compare, with what each costs to build |
| 15c | **The choice,** then the build, a step per area |

Known already, to look at first: menus open under the kit, so a menu
needs scrolling to reach (the user's call on 0.1.0's feedback - open
again here); the Sound menu has grown long; the status bar covers the
page when scrolled; the kit drawing's taps (about 34 px since the load
buttons came).

Asked by the user (2026-12-10):

- **Tempo in a block of its own:** BPM and Tap tempo together - the
  tempo is the drums' as much as the metronome's - and the metronome's
  band one line, without the BPM. The spec's screen table changes with
  it.
- **The menus look raw** - Sound, Grooves and Settings above all: a
  real design for them, not only a tidy-up.
- **The Hi-hat menu got hard to work with** once the swing sliders came
  in (the user, 2026-12-17, on the phone).

The user's ideas (2026-12-17), a starting point for 15b:

- **A dashboard fixed at the bottom,** grown from today's transport
  panel - Start and the controls around it - always in reach.
- **Screens it switches between,** instead of menus under the kit:
  Sound, Grooves, Settings; a main screen with the notation and Edit's
  squares; perhaps another with the drums' settings and the kit drawing.

### At the end: once the app is ready for normal use

Moved here by the user (2026-12-17): the looper, iOS and distribution
wait until the app is ready for everyday use. Their numbers stay, as
other notes refer to them.

#### 12. The looper uses `drum-patterns`

In looper-pedal's step 14. Once the looper drives `Groove`, `dpg-play`
can go: it is then no longer its only caller outside the tests (step
10's review, #20).

#### 13. iOS

Needs a Mac and an Apple developer account.

#### 16. Distribution and income

Asked by the user (2026-12-07): after the first real release, find out
how to get the app to its people and earn a little from it - the US
market first, others if they pay off. Research first, no code until
the user picks.

| Sub-step | What |
|---|---|
| 16a | **The research**, a report with sources and a recommendation: who buys (drummers, learners, teachers, schools) and where they look; the competitors and their prices; the stores (Google Play, later the App Store, for Windows the Microsoft Store, itch.io or a site of our own); the markets (the US, then the EU, the UK, others - prices per country); the models (paid, free with a one-time unlock, tips, a subscription; no ads in a practice tool); what each costs to set up - fees, a merchant account, taxes and payouts where the user lives, store rules on privacy and content |
| 16b | **The choice,** with the author: the spec is his, so his share and his say come before any price |
| 16c | **The setup:** store listings (text, screenshots, a short video, in English first) - Google Play first, signed with the upload key (README) - the price or the unlock in the app, the payout |

To settle on the way:

- **The licence.** MIT and a public repo let anyone build the app free;
  selling it then means selling the convenience. A paid app may want
  the repo private or another licence - decided with the author
  (*Open decisions*).
- **What may be sold.** Only sounds we may ship (rule 5): a kit sold
  inside the app needs its own licence.
- **If the app goes free with a paid unlock,** what's locked shapes the
  screen - noted when step 15 makes its choice, though 16 now comes
  after it.

## Later (unordered)

- A sample's level and length: a waveform with start and end handles
  (the author, 2026-11-30) - silence at both ends is already cut on
  loading - and a level per file: the user's own samples play quieter
  than the presets (the user, 2026-12-10). Options: a gain per file in
  `kit.json`, set by ear; or each file matched to the presets' level on
  loading. The drum's fader only moves all of its sounds together.
- **Modes** (the user, 2026-12-10), one app, chosen at the start or in
  Settings:
  - *Pattern notes* - today's: generate, read and practise a groove.
  - *Song*, as a drum pedal plays it: a song in parts (intro, verse,
    chorus, outro), each a groove, with fills and transitions between
    them, moved on by a tap - and, for hands-free playing, a footswitch
    (Bluetooth or MIDI) to look into.
  - *The looper's drum machine* - with step 12; maybe a bass line
    following the groove, to think through.
- Tune the presets and the six clicks by ear - good enough for the MVP
  (the user, 2026-11-30). `render_presets` writes them to `samples/`. A
  CC0 acoustic kit could replace the Rock stand-in.
- Recording samples inside the app (needs the mic and an input stream -
  the looper knows how).
- Time signatures other than 4/4 - the model allows them from step 2;
  the rules and the UI come later. The user's idea (2026-12-17): the
  grid as a row of cells - a quarter or an 8th each, swinging its
  second hit - so 7/8 is seven 8th cells.
- Sign the Windows builds: every release ships a setup (`pnpm tauri
  build`), unsigned, so SmartScreen warns ("More info", "Run anyway").
- Playing with the screen off worked on the test phone without a
  foreground service; other vendors' battery savers may stop it. Look
  into it once the app reaches other phones.
- MIDI export.
