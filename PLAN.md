# Drum Pattern Generator - Plan

Forward-looking: what's left to build, in what order, and the decisions
that shouldn't drift. What the app does is [docs/spec.md](docs/spec.md);
how it works is [docs/design.md](docs/design.md); what exists is in
README.

## Product

- **For drummers and learners:** generate a groove, read it, hear it,
  practise it. The groove on one screen, metronome-simple.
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
  Sound screen); the format leaves room for more layers. Built-in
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

Ordered. One step at a time, each a commit. Steps 1-11, 14, 15 and 17
are done: what they built is in README, how it works in
[docs/design.md](docs/design.md), and git keeps their history.

### Next session - start here

1. **0.8.0 is built** (2026-12-21): the UI polished after 0.7.0, in two
   rounds, and a review's fixes; the user sends it. The author's
   feedback comes when he has some.
2. **UI polish is done** (2026-12-21), two rounds of the user's notes:
   the Bars row and ✎ on the left, sheets closed by a swipe, the flat
   look, Edit as one button, a Crash level, Settings' Corners (Square,
   Rounded, Round), softer colours, the kit in the theme's colours, an
   app icon. A review after it (`.claude/plans/review-2026-12-21.md`)
   had every finding fixed. The agent's notes: `.claude/plans/ux-polish.md`.
   Step 15's notes stay in `.claude/plans/ux-15a.md` to `ux-15c.md`,
   its mockups on the design canvas
   (https://claude.ai/artifact/GV1uo8Y6QFG2gTotAbXKiD, private).
3. **First, the looper's 0.2.0** (the user, 2026-12-24), in its own
   repo and plan. UI polish here waits until the user wants it. Then
   *The family*, below.
4. **Next here** (the user, 2026-12-21), in this order:
   - **UI polish, round 3:** the user's minor fixes and ideas, brought
     to the session. Each one is a step, planned first, as in rounds 1
     and 2. Among them is the one question left from round 2: whether
     Round corners keep the Tap tempo and Bars rows as pills (as now) or
     give them the old corners.
   - **The author's feedback on 0.8.0**, when it comes: triaged into
     the ordered steps here and the spec's *Open questions*, as with
     0.1.0.
   - **Then the plan:** something from *Later* (the Ride first in
     mind). Steps 13 and 16 wait until the app is ready for normal
     use (the user, 2026-12-17); step 12 comes earlier, in *The family*.

Still the user's to say: step 14's tap rules were the agent's choices,
"for the user to check" - they are in docs/design.md (*Notes by hand*).

How to check and build (Windows side, from WSL through
`powershell.exe`): `cargo fmt --all`, `cargo test --workspace`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc
--workspace --no-deps`; `pnpm test` and `pnpm build` in `app/`; the
phone build is the Developer Mode workaround in README (copy the `.so`, then
`gradlew --no-daemon assembleArm64Debug -x rustBuildArm64Debug`, then
`adb install -r`).

### The family: the drums and the looper from shared parts

The user's ideas (2026-12-24): the apps as bricks, built from the same
crates. In this order, each step deciding the next:

| Step | What | To settle |
|---|---|---|
| 1 | **The looper's 0.2.0** | - |
| 2 | **`drum-patterns` in the looper** (step 12): the first shared brick | The looper is open source, this repo private: a public build can't fetch a private crate |
| 3 | **A common repo**, and **the looper on Tauri**: decided by what step 2 showed | One repo has one visibility, so the author's say comes first. Tauri is worth it for a shared UI, and costs the looper a web view |
| 4 | **The drums as a VST plugin**: a small experiment in REAPER. The looper later, if at all: its recording would have to follow the DAW | Following the DAW's tempo and position; the Vue UI without Tauri's window; the Rust libraries' licences |

**One app holding both** is where this leads: our own parts in one
window, not a host for any plugin - that is a DAW. The looper with the
drums inside (its step 14) is the first version of it.

### At the end: once the app is ready for normal use

Moved here by the user (2026-12-17): iOS and distribution wait until
the app is ready for everyday use; step 12 moved up to *The family*
(2026-12-24). The numbers stay, as other notes refer to them.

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
  screen - step 15's screens were drawn without a lock in mind.

## Later (unordered)

- **Ride** (the user, 2026-12-21): a ride cymbal - in place of the
  hi-hat, or a ride sound in the Hi-hat sheet. How is undecided; not
  to be forgotten.
- A sample's level and length: a waveform with start and end handles
  (the author, 2026-11-30) - silence at both ends is already cut on
  loading - and a level per file: the user's own samples play quieter
  than the presets (the user, 2026-12-10). Options: a gain per file in
  `kit.json`, set by ear; or each file matched to the presets' level on
  loading. The drum's level only moves all of its sounds together.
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
