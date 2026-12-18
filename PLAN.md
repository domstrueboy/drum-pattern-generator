# Drum Pattern Generator - Plan

Forward-looking: what's left to build, in what order, and the decisions
that shouldn't drift. What the app does is [docs/spec.md](docs/spec.md);
what exists is in README.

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
  passed on the test phone - see *Android notes*.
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
  The phone's language picks until Settings gets a language choice
  (step 8).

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

## Android notes

From the step 1 spike (branch `spike/tauri-android`, kept, never
merged). They constrain steps 4, 5 and 10.

| Finding | Consequence |
|---|---|
| Loop steady while scrolling and tapping; WAV picked from storage and played; playback survives a locked screen; playhead in step with the sound | Tauri passes the gate |
| AAudio needs API 26; Tauri's default minSdk 24 fails to link `-laaudio` | `bundle.android.minSdkVersion: 26` |
| cpal asks for AAudio's low-latency mode only with its `realtime` feature; without it output lagged 0.3-0.5 s | `dpg-hal` enables `realtime` |
| AAudio's default buffer is its whole capacity (2048 frames, 43 ms); a fixed 256-frame request keeps 512 | `dpg-hal` asks for a fixed buffer on Android; total output latency 43 ms, 0 xruns |
| The remaining 32 ms is the phone's fast-mixer path: its MediaTek driver refuses MMAP for the speaker | 43 ms is the floor on this phone's speaker; it only matters for live pads, which the spec doesn't have |
| Output latency is reported per callback (`playback - callback` timestamps) | The playhead and kit highlights subtract it, so they match what's heard on any output, Bluetooth included |
| Picking a file: the dialog plugin returns a `content://` URI; the fs plugin reads it from Rust | No storage permission needed; no JS file access |
| Screen off worked without a foreground service on the test phone | The spec wants it on by default, with a setting to turn it off. Other vendors' battery savers may still stop it - revisit in step 11 |
| The test phone's screen is 1200 px at 520 dpi: 369 CSS px wide, about 353 inside a row's padding | Lay rows out for it: a row's line breaks where its groups don't fit, so count the widths |
| `tauri android build/dev` symlinks the library into `jniLibs`, which Windows refuses without Developer Mode | Turn on Developer Mode, or copy the `.so` and run `gradlew assembleArm64Debug -x rustBuildArm64Debug` |

## Roadmap

Ordered. One step at a time, each a commit.

### Next session - start here

1. **0.6.0 is built** (2026-12-17, 11f): the user sends it. Step 14
   is done; the author's feedback comes when he has some.
2. **Step 17, a second code and plan review** (the user, 2026-12-18):
   17a-17c done, `.claude/plans/review-2.md`; the user picks, then 17d.
3. Then step 15 (the UI/UX session - every function is in now), from
   the user's ideas there. Steps 12, 13 and 16 come at the end, once
   the app is ready for normal use (the user, 2026-12-17).

How to check and build (Windows side, from WSL through
`powershell.exe`): `cargo fmt --all`, `cargo test --workspace`,
`cargo clippy --workspace --all-targets -- -D warnings`, `cargo doc
--workspace --no-deps`; `pnpm build` in `app/`; the phone build is the
Developer Mode workaround in *Android notes* (copy the `.so`, then
`gradlew --no-daemon assembleArm64Debug -x rustBuildArm64Debug`, then
`adb install -r`).

### 2. `drum-patterns`

Pure, tested, one commit per sub-step. Randomness through `rand`: every
generator takes `&mut impl Rng` from the caller. The crash isn't here -
it follows bars of playback, so it's the engine's (step 4).

Done: 2a (the model), 2b (count and konnakol), 2c (hi-hat pulse),
2d (snare feel and accents), 2e (base kicks), 2f (ghost notes and extra
kicks, on one difficulty ladder - the app keeps the level), 2g (Random:
a seeded set of N variants; the app keeps seed, N and index), 2h
(`Groove`: settings plus one seed build a whole pattern - the looper's
way in, and the app's first pattern; after that the app keeps the
pattern and regenerates parts by hand).

### 3. `dpg-samples`

Audio file bytes (Android gives a content link, not a path) to a
ready-to-play mono `f32` sound. Symphonia decodes, rubato resamples.
Test tones are made by ffmpeg from a formula
(`crates/dpg-samples/testdata/make.ps1`).

Done: 3a (decode WAV / FLAC / MP3 / M4A to mono at the file's rate;
over 10 s is refused), 3b (resample to the device rate; rubato's `Fft`,
its delay taken off so a hit stays on time), 3c (trim from 1 ms
before the hit, -40 dB below the peak, to where the ring falls to
-60 dB; one gain per instrument brings its loudest peak to full scale,
so a ghost sample stays quieter), 3d (`Kit` and `Sound`: 1 or 2
samples, accent / normal / ghost at 0 / -4 / -14 dB, or the ghost
sample at the normal gain; `Sound::load` runs the whole chain).

The local DP-2000 kit loads (`DPG_KIT_DIR`, ignored test): its files
already start on the hit; its ghost sample peaks 28 dB below the normal
one - judge by ear in step 4 whether that is too quiet on a phone.

### 4. `dpg-hal` and `dpg-engine`

UI -> audio: atomics for continuous values (faders, BPM, mute, solo);
a pattern or a kit is built whole off the audio thread, sent through an
rtrb queue, swapped in, and the old one sent back to be freed. Voices
still ringing on a replaced kit finish on it first. The position comes
back as an atomic.

Decided: a new pattern plays at once, from the same place in the bar;
metronome - bar's first beat a higher click, beats normal, subdivisions
quieter; a solo silences the crash; BPM 30-300.

Done: 4a (`dpg-hal`: `CpalOutput` opens the default output - fixed 256
frames on Android, `realtime`, any format to `f32` - clips once on the
way out, flags a lost device; `MockOutput` for tests; the `cpal`
feature is off for crates that only need the trait), 4b (`Clock`:
each tick rounded from an exact anchor, played exactly once whatever
the block sizes; a tempo change carries the beat on; BPM counts the
time signature's beat), 4c (`Voices`: 32 plus 8 fading, the oldest
fades out in 5 ms when full, Stop fades all and drops hits not started;
voices hold a `SampleId`, never a sample. `MixControls`: atomics for
levels, solo, mute, Drums; squared fader taper; gains slide across a
block. Defaults: drum faders full, Drums and Metronome at 0.8), 4d
(`Engine` plays on the clock and `Remote` drives it: Start always
starts from the top; the newest pattern or kit wins, one not taken yet
waits in the remote; up to 4 kits held while old ones ring out; the
position is the tick being heard, latency taken off; a counting
allocator fails a test if the audio thread allocates or frees. Tempo
starts at 120), 4e (metronome: clicks on
playback ticks, so they keep going through bar skip; a 2 kHz click on
the bar's first beat, 1 kHz on the others, subdivisions 8 dB down, 40 ms
each - by ear in 4g; a subdivision off the tick grid plays beats only;
`click_at` also tells the UI when Tap tempo blinks. Tap tempo: whole
BPM from the last 4 gaps; a 2.5 s pause or a 40% change starts afresh).

4f (playback rules, all counted in bars of playback: `BarSkip` silences
the drums and the crash, never the metronome; `CrashRule` adds a crash
on a bar's first beat unless the pattern has one there; a dotted
hi-hat runs on across loops - `Groove::build_laps` builds each lap until
it lines up again, at most 3, and the engine plays them in turn. The
engine now takes the newest of several queued patterns at once, so the
first tick never plays a stale one).

Kit highlights: the UI works them out from the position, the laps it
sent, `BarSkip` and `CrashRule` - the same pure rules the engine plays
by. For step 5: Random's variants on a dotted pulse need a seed per lap
(`Groove` uses part `4 + 8 * lap`).

4g (`dpg-play`: a terminal player - a command a line, the groove shown
as a text grid, the local kit at the device's rate. `CpalOutput::open`
now takes a function that builds the renderer for the device, since
the engine needs its rate. First run: Audient iD4 at 44.1 kHz, 32 ms,
0 xruns. By ear, the levels, clicks, crash and faders all stay as
they are). Step 4 is done.

### 5. First real UI

The whole screen on the phone, plain visuals: bars, metronome,
transport, VexFlow notation, faders, the three instrument submenus.
The notation redraws the hi-hat on each loop while a dotted pulse
drifts. The author's prototype ([docs/mockup.html](docs/mockup.html)) is the
reference for order and colour (dark; hi-hat cyan, snare white, kick
orange), reflowed for portrait; where it and the spec differ, the spec
wins. Landscape and the orientation button (four orientations, no
auto-rotate) follow once portrait works; the button needs a small
Kotlin call (`setRequestedOrientation`).

The logic stays in Rust, where it is tested; the UI renders a state
snapshot and sends commands.

| Sub-step | What |
|---|---|
| 5a | **App shell on main.** Tauri 2 + Vue 3 in `app/` (from the spike, renamed), `app/src-tauri` a workspace member. The engine opens at launch with a **placeholder kit synthesized in Rust** (`dpg-samples`, shippable - no licensed audio), until step 6's presets. One Start/Stop and the BPM, on the desktop and on the phone. |
| 5b | **`dpg-session`** (new crate, no Tauri): the screen's state and every command - groove settings, the laps, Random's variants and index, Generate's ladders (each press harder), bars, metronome, bar skip, crash, mixer - driving a `Remote`. Tauri commands stay thin; each returns the new snapshot. |
| 5c | **Notation spelling** in `dpg-session`: laps to notes a beat - value, dot, tuplet, rests, beam groups - plus the note-value row, the count, and konnakol only under notes. VexFlow only draws what it's given. |
| 5d | **The portrait screen** without notation: Bars, Metronome, transport (Tap tempo, Start/Stop, Drums and Metronome faders), the instrument buttons with fader, S and M. Color, Sound and Settings shown, inert until steps 6-8. |
| 5e | **Notation** with VexFlow at the real width, stacked or scrolled; the playhead from the engine's position; a dotted hi-hat redrawn on each lap. |
| 5f | **Submenus:** Hi-hat, Snare, Kick, Bar skip, Crash - under the notation and transport, Back at the top, the instrument buttons pinned. |
| 5g | **On the phone:** build, install, check the playhead against the sound, the touch sizes, the screen off; fix what's found. |
| 5h | **Landscape** and the orientation button. |

Not in step 5: state across launches (step 8), sounds (6), the kit
photo, colour and Tap tempo's blink (7).

Done: 5a (`app/` on main, crate `dpg-app` in the workspace, identifier
`com.drumpatterngenerator.app`, Android project generated afresh;
`dpg_samples::placeholder_kit` - a falling sine, tone and noise, fixed
noise seed; on the desktop: Audient at 44.1 kHz, 32 ms, 0 xruns; on
the phone it plays), 5b (`dpg-session`: `Parts` keeps each part's
settings and seed, so Generate or Random redraws one part and only
those fitted around it move; laps rebuilt whole on each change.
Generate climbs a ladder that a new count restarts; Random steps a set
of N, Generate draws a new set. Commands and the snapshot are serde
types; the shell has one `send` command. The UI's copies are written
by ts-rs on `cargo test` (`app/src/generated/`, since 10c). A lost output - a phone call took it - is opened again on
the next refresh; `Session::reconnect` carries every setting over,
stopped), 5c (`notation`: each beat on the coarsest grid holding its
notes - 16ths, 8th triplets (3:2), 16th triplets (6:4), and 12:8 32nds
for 16ths and 8th triplets together; two beats holding only
quarter-triplet notes share one bracket. A note lasts to the next one
inside its beat, rests split where the beat divides, nothing is tied
across beats - a dotted pulse is written beat by beat. The snapshot
carries one `Notation` a lap). 5d (the portrait screen without notation: Bars,
Metronome, transport, instrument strips; one snapshot shared by every
component; Bar skip, the sound, Color/Sound/Settings and the instrument
buttons are shown but wait for 5f and steps 6-8), 5e (VexFlow 5.0.0,
pinned - the newer 5.x came in a burst of releases days old; Bravura
bundled, so no network. A bar a row or all in one scrolled row, each
bar the panel's width; a busy bar is drawn smaller rather than cut off.
No staff lines or barlines. The count, values and konnakol are placed
by where VexFlow put the notes. The playhead comes from Rust once a
screen frame: `Glide` carries the engine's per-block report on at the
tempo, never back; the lap it names picks which lap is drawn, so a
dotted hi-hat changes each pass. Scrolled follows the bar playing. A
value is written where it changes in a beat - over every note, 16th
triplets overlapped), 5f (the five submenus open beside the instrument
buttons, over the faders and photo, and scroll into view; the buttons
keep their rows. Bar skip is a toggle: off, it opens its menu; on, it
turns off. A Bar skip or Crash choice closes its menu; the instrument
menus stay until Back. The snapshot reports the menus' limits, so the
UI keeps no copy of them; hi-hat accents added at the user's request,
missed in the spec: off, on the beats or on the и - `hi_hat_accents`
in `drum-patterns`, a field of `Groove` too; at the user's request
too, 1 snare accent, and the first base kick always on the 1 - so
snare accents keep off the 1), 5g (on the test phone, 369 x ~760 CSS
px: the screen fits without scrolling after tighter spacing, touch
targets still 40 px; 48 kHz, 40 ms, 0 xruns; the groove plays on with
the screen locked; the playhead matches the sound. Found and fixed: the
line stuck after Stop and Start - the screen doesn't ask while stopped,
so `Glide` now takes a report behind the last one as a new Start), 5h
(the arrow button calls `window.DpgOrientation.next()`, a JavaScript
interface `MainActivity.kt` adds to the WebView, which sets
`requestedOrientation` - portrait at launch, a quarter turn each press;
on the desktop the button is hidden. Landscape, by the author's choice:
notation and kit on the left, the other rows on the right, each side
scrolling on its own if it must; one bar is drawn to fit the height.
Upside down the camera cutout takes the bottom, so portrait was
tightened again and the developer's status line is hidden on phones).
Step 5 is done.

### 6. Sounds

Five presets per instrument and five metronome sounds - synthesized
where the character allows (Electro, Hip-hop, clicks), samples we may
ship otherwise (the author recording a kit is the best source). User
sample import.

Every sound is made or decoded off the audio thread and handed over
whole (rule 4): the session builds a `Kit` from each instrument's choice
and sends it with `Remote::set_kit`, which already swaps kits between
blocks.

| Sub-step | What |
|---|---|
| 6a | **Metronome sounds:** the five the spec names - click, Ableton-style click, cowbell, high clave (CR-78 style), bongo - and an electronic beep the user asked for (like their Nux DP-2000's), synthesized, each with a higher one for the bar's first beat. The 🔊 button steps through them and shows the name. |
| 6b | **A preset per instrument** in `dpg-session`: hi-hat, snare and kick each choose one, the crash follows the hi-hat's; the session builds the kit and sends it, also while playing. The placeholder kit becomes the first preset. (Changed after 6d at the user's request: one choice for the whole kit.) |
| 6c | **The five presets, synthesized** in `dpg-samples` at the output's rate - kick, snare, hi-hat, crash each: Electro (808-style) and Hip-hop (909-style) for good; Rock, Jazz and Metal as stand-ins until the author's recordings replace them. |
| 6d | **Sound menu:** opens from Sound, like the others; a row per instrument with its five presets. |
| 6e1 | **Your own kits in `dpg-session`:** a `UserKit` (name, the preset filling the gaps, 1 or 2 files an instrument, their bytes kept for a new rate) and a `Library` folder of them (`<id>/kit.json` plus the copied files). Commands: new, edit, fill, clear a file, save, cancel, delete, choose; `Session::set_sample` takes a picked file's bytes. The kit being made is the kit playing; Cancel goes back. Errors in the snapshot as codes the UI words. |
| 6e2 | **Pick and save in the app:** the dialog and fs plugins pick and read a file in Rust (as the spike did), the library in the app's data folder; the Sound menu lists saved kits after the presets, each with Edit and Delete, and New kit opens the editor - a row an instrument (Normal, Ghost, clear), the filling preset, a name, Save and Cancel. On the desktop first; the SSD5 test kit is the first. |
| 6f | **On the phone:** switching while playing, your own samples from storage, the five clicks by ear; fix what's found. |

Decided with the user (2026-11-28): Rock, Jazz and Metal start as
synthesized stand-ins, so all five buttons work and nothing licensed
ships; one choice switches the whole kit (the user, after 6d - it
replaced "the crash follows the hi-hat"); 6e adds
`tauri-plugin-dialog` 2.8.4 and `tauri-plugin-fs` 2.7.1, pinned. Your
own kits (the user, before 6e): an instrument without a file plays the
preset the kit was started from; a picked file plays at once, before
Save; a saved kit can be chosen, edited and deleted.

Not in step 6: remembering which kit was chosen across launches (step
8). Saved kits stay - they are files.

Done: 6a (`dpg-engine::clicks`: six sounds made when the engine is
built - sine click, three-partial wood tick, two band-limited squares
for the cowbell, fast sine clave, pitch-dropping bongo, a held square
beep; each normalised to full scale. `Remote::set_click_sound`, read
once a block; a click already ringing finishes in its old sound. The
session's `MetronomeSound` steps to the next and survives a reconnect),
6b (`dpg_samples::Preset` and `preset_sound` - every preset the
placeholder's sound until 6c; the session owns the kit: built from each
instrument's choice at `Remote::rate`, changed one instrument at a time
and sent as a copy, made afresh on a reconnect at the new rate. The
shell no longer loads a kit; the session now uses `dpg-samples`), 6c
(`dsp`: seeded noise, envelopes, one-pole and band-pass filters, a
falling sine, the 808's six-square metal; `presets`: one recipe each
for kick, snare and cymbal, five rows of numbers a style. The
placeholder kit is gone. `render_presets` (an example) writes every
sound and a groove a style to WAV under `samples/` for listening), 6d
(the Sound button opens a menu where the others do: a row of five per
instrument, the chosen one lit, a note that the crash follows the
hi-hat). After trying it the user asked for one choice for the whole
kit: the session keeps one `Preset`, the menu one row of five, and
kits of the user's own will join that list (6e)), 6e1 (`kits`:
`UserKit` and `Library` - a folder a kit, `kit.json` naming the copied
files as `snare-ghost.wav`; a damaged kit is left out of the list, and
a save replaces the old folder only once the new one is whole. The
session keeps the choice - a preset or a saved kit, its files held for
a new rate - and the editor, whose kit plays while open; a picked file
is decoded on the command thread, so a slow one only holds the playhead
for a moment, never the sound. `kitError` in the snapshot is a code the
UI words; any command clears it. `Command` is no longer `Copy`), 6e2
(the shell picks and reads a file in Rust - `pick_sample`, the picker
waiting off the main thread and the session locked only to decode;
kits in the app data folder's `kits/`, set in `setup` once the folder
is known. The Sound menu lists My kits under the presets - choose,
Edit, Delete pressed twice - and New kit; the editor takes its place:
Name, a row an instrument with Normal and Ghost (Ghost only after
Normal) and a remove button, the filling preset, Save and Cancel. Back
leaves the editor open, so its kit keeps playing until Save or Cancel.
After the user's first kit (SSD5): only the snare offers a ghost file -
nothing else gets ghost hits; and a kit of one's own is levelled as one
(`Sound::load_together`), so it keeps its recorded balance - levelled
an instrument at a time, the SSD5 hi-hat came out 16 dB louder against
the snare and buried the backbeat. Presets stay as they are), 6f (on
the test phone: the SSD5 kit made from `Music/SSD5`, saved and played;
the picker's `content://` links carry the path, so files show their
real names - no `ContentResolver` lookup needed; "it works good", the
user). Step 6 is done.

### 7. Look

The kit photo with per-drum highlights (an image of our own, each
drum's position known), the themes, tap tempo
blinking in time.

How step 7 went, with the answers to the spec's questions before it
(A1, A2):

The spec's eight open questions were answered by the user on
2026-11-30 and are rules now (docs/spec.md). Three of them change the
app, and so does one more wish; then step 7.

| Step | What |
|---|---|
| A1 | **Defaults and Never:** the hi-hat's accents start on the beats; the crash menu gets **Never** first (`CrashRule::Never` in the engine, its name in the session, EN/RU labels). The ghost-note and extra-kick level reads **Difficulty 2/4** (it said Level). |
| A2 | **Crash with the instruments:** the Crash button leaves the Bars row and sits last under Hi-hat, Snare and Kick, in portrait and landscape; its menu opens where theirs do. |
| 7a | **A kit drawing of our own** as a stub for the photo: a vector kit (SVG) with the hi-hat, snare, kick and crash where the buttons are, ready for 7's highlights. |

Done: A1 (`CrashRule::Never`, packed as `0x200`; the session's
`CrashName` reads `"never"`, `"once"` or `{"every": 4}` in commands and
the snapshot; `dpg-play` takes `c never`), A2 (Crash is the kit
panel's fourth row, under Kick, with its choice beside it in place of
a fader; the Bars row ends with Bar skip), 7a (`KitDrawing.vue`: an
SVG kit from the drummer's seat, fixed at the four rows' 176 px and cut
off on the right; hi-hat, snare and kick centred on their buttons'
rows, the crash above, each in its button's colour; toms and a ride
only on wider screens; each drum a `data-drum` group). After seeing it
the user asked for the whole kit on the left, with only the drums the
app plays, and for the drums to open their menus too - backing up the
buttons, not replacing them (a try without buttons didn't feel useful).
Now: the drawing (hi-hat, snare, kick, crash), the four buttons, then
the faders with S and M - the crash's row shows where it plays - and
every menu under them, full width, so nothing moves. The drum whose
menu is open is lit, the rest dim. Tap zones stay 40 px or more down
to a 360 px phone (faders keep 136 px). 7b (the kit lights up as it's
heard: `dpg_engine::hits_at` is what plays at a tick - laps, bar skip,
the crash rule - now shared by the engine's scheduler and the session's
`lights`, so the two can't disagree. `Playhead` carries `lit`, each
drum 0-1: by how hard the hit (accent 1, normal 0.75, ghost 0.4),
fading over 0.15 s, dark where the mix silences it. One playhead poll
in `App.vue` feeds the notation and the kit; the drawing flashes each
head or cymbal in its colour with a halo), 7c (Tap tempo blinks while
playing: `blink` in the playhead from the metronome's `click_at` - 1 on
a beat, 0.4 on the chosen subdivision, heard or not - fading like the
kit's lights; the button glows the metronome's amber).

7d, the Color menu (2026-11-30): first two faders - a background
colour white through pastels to black, and generated textures (stone,
wood, sand, concrete, linen) - then, after the user tried them, eight
themes instead: four dark (Black, Navy, Plum, Green), four light (White,
Cream, Rose, Sky). Textures are out.

Done: 7d (the session's `Theme`, Black first; `look.ts` holds each
theme's two colours and whether it's light; the Color menu shows them
as swatches in a Dark and a Light row. A light theme sets
`data-theme="light"`, whose tokens darken the ink and the drum colours;
the hard-coded translucent whites and blacks are tokens now; muted text
is see-through so it reads on any theme; the kit drawing keeps the
bright `--kit-*` colours on its dark frame; the notation redraws when
the ink changes. The snare in the drawing is deeper, at the user's
wish; then, at the user's wish, the themes moved into a Settings menu
and the Color button went). Step 7 is done.

The presets and clicks are good enough for the MVP (the user,
2026-11-30); tuning them is in *Later*. The stuck playhead didn't come
back - dropped.

### 8. Saved grooves and settings

Save a groove and open it again; the Settings menu with "play with
the screen off"; every launch where the last left off. A saved groove
stores its hits, not just its seeds: `rand` may change its generator.

Decided with the user (2026-11-30): a launch brings back everything -
the groove, BPM, metronome, bars, Bar skip, crash, mixer, kit, theme -
only playing stops. Grooves get a button of their own between Sound
and Settings: Save with a name, My grooves with Open and Delete, as My
kits. A saved groove keeps the pattern and tempo - hits, menu choices,
bars, Bar skip, crash, BPM - not the kit, mixer, metronome or theme.
Settings gets Language: the phone's, English or Russian.

| Sub-step | What |
|---|---|
| 8a | **A groove as data** in `dpg-session`: `GrooveFile` (versioned JSON) - the laps' hits, `Parts` with every seed, bars, Bar skip, crash, BPM; `Session::groove` and `open_groove`, which takes the hits as saved and checks every value first. |
| 8b | **Where it left off:** the groove plus metronome, mixer, kit choice, theme and view in the app's data folder, written as they change and read at launch. |
| 8c | **Saved grooves:** a folder of them like the kits; the Grooves button and menu. |
| 8d | **Settings:** Play with the screen off (off: playing stops when the app goes to the background) and Language. |
| 8e | **On the phone:** all of it, across a restart and an update. |

Done: 8a (`groove.rs`: `GrooveFile`, `PartsFile`, `HitFile` - plain
serde types, so `drum-patterns` stays free of serde; version 1, the
only one read; a file is checked - tempo, Bar skip, time, bars, every
count and level, Random's sets, each hit's tick - before it changes
anything), 8b (`state.rs`: `StateFile` - the groove file, metronome,
mixer, kit choice, theme, view; `Session::state` and `restore`, which
brings back what checks out and never starts playing; a lost saved kit
leaves the preset, quietly. The shell reads `state.json` from the data
folder in `setup`, before the UI asks, and a thread writes it a second
after a command changes something - whole, through a file beside it -
only when it differs. Tried on the desktop: ten changes, the app
killed, everything back on the next launch), 8c (`grooves.rs`:
`Grooves`, a folder of `{id}.json` - the name and the groove file -
beside `kits/` in the data folder; Save, Open, Delete; the Grooves
button and menu), 8d (Play with the screen off and Language in the
session, the snapshot and `state.json` - a state from before them gets
their defaults; `Session::backgrounded` stops playing when the first is
off, called on Android's `Suspended`, i.e. `onPause`; the labels switch
language live), 8e (on the phone, 2026-12-01: "okay for now" - the
taller transport row included). Step 8 is done.

### 9. The author's feedback on 0.1.0

From his message of 2026-11-30, triaged as agreed: the labels are
fixed; the rest waits for the user's "agree" (Small, Medium) or a talk
with the author (*live* - he offered to explain those in person; they're
in the spec's *Open questions*). Generator changes go into
`drum-patterns`, which the looper shares.

He liked: the scrolled view, Bar skip, the crash's options, Density,
and the Kick menu ("works the most correctly"). The preset sounds are
placeholders to him too.

| # | The author asks | Kind | Recommendation |
|---|---|---|---|
| 9a | Russian labels: Время (was Основной ритм), Доп. акценты, Призрачные ноты / Призрачный (was гоуст), Основные бочки (8-ые), Доп. бочки (16-ые) | Fix | Done; English to match: Extra accents, Base kicks (8ths), Extra kicks (16ths) |
| 9b | Bars row: Stacked / Scrolled apart from the bar count - at the right edge, or a row of their own | Small | The right edge: no height lost |
| 9c | BPM: holding - or + keeps changing it; add -5 / +5, as stock metronomes do | Small | Both. The hold repeats in the UI - input, not timing; the BPM stays Rust's |
| 9d | Density tied visually to Random, since it only acts on Random | Small | A frame round the two |
| 9e | The drum buttons only as wide as "Хай-хет" | Small | With 9n, which needs the room |
| 9f | Dotted pulses (4., 8.) start over with each loop of the pattern: 1 bar repeats every bar; 2 bars drift for 2 bars, then start over | Medium | Agree - simpler than now: one lap, no hi-hat redrawn each loop. The spec's drift across loops goes |
| 9g | Hi-hat Random: one button, no count; endless variants, back and forward; a way to keep one | Medium | Random = a fresh variant; back and forward step through those heard; keeping one is a saved groove (8c). The groove file's Random fields change before anyone has saved one |
| 9h | Snare accents: Generate places them once and repeats them every bar; a Random beside it scatters them per bar (today's behaviour) | Medium | Agree |
| 9i | Ghost notes: Generate repeats one bar's ghosts every bar (levels as now); Random takes a count for the whole phrase, spread evenly over its bars, no numbered variants | Medium | Agree; Random as 9g, with its own count |
| 9j | Kick: Random with a count - kicks anywhere on 8ths and 16ths, across the phrase | Medium | Agree, as 9i's Random |
| 9k | Half and double time move only the snare: kicks and hi-hats stay; where the snare lands on a kick, the snare wins | Medium, *live* | Agree; confirm live that base kicks keep avoiding the basic feel's 2 and 4 and a kick under the new snare is dropped |
| 9l | Triplet pulses reshape the groove: displaced kicks on the triplet grid, the "и" accent on the third of three | Big, *live* | Ask him to show it, then a rule per part |
| 9m | Orientation: one portrait and one landscape, or a lock like Android's - press, turn freely, press again to fix | Small | The lock: it covers both his options |
| 9n | A load icon on each drum's row replaces that one sound, in place of New kit | Medium, *live* | Ask where the sound goes. Recommend: into a kit of one's own made from the kit playing, saved at once; naming and deleting stay in the Sound menu |
| 9o | Submenus open right under the button pressed (Bar skip under the Bars row) | Clash | The user's call (2026-11-30): every menu under the kit, so nothing moves. The user settles it |
| 9p | Presets from Addictive Drums or Slate samples | Licence | Can't ship (rule 5, their licences). Options: a CC0 kit, a kit he records himself, a licence bought. Ask him |
| - | Trim a sample: a waveform with start and end handles | Later | Silence at both ends is cut already (`dpg-samples` trim); an editor goes to *Later* |
| - | Tap notes into the staff, the menus following | Later | Big: the menus would have to read a hand-made groove. Step 14 (the user, 2026-12-07) |

Decided (the user, 2026-12-01): 9b, 9c, 9d, 9f, 9g, 9h, 9i, 9j and 9m
agreed, as recommended; 9o - menus stay under the kit, so nothing on
the screen moves. 9e waits for 9n, which waits for the author.

The author's answers (relayed by the user, 2026-12-07):

| # | He says | Now |
|---|---|---|
| 9k | Both readings are right: base kicks keep avoiding basic's 2 and 4; a kick under the moved snare goes | Ready: 9.7 |
| 9l | Everything moves to the triplet grid, "from 8 to 12", snare and kicks too | The rest as the agent read it - 9.9b, settled with 0.5.0 |
| 9n | Kits are added, deleted and edited on purpose; a drum's new sound edits the kit playing. Presets editable but restorable to factory; or copied and the copy edited; or a new kit on the base of an existing one. "As the Nux DP-2000 does it" | A new kit model, not our recommendation: 9.8, with 9e. Spec question 5 (the user, 2026-12-07): a change is kept at once; presets restored all together |
| 9p | Later; for now nothing but the generated sounds ships, users add their own | Closed: as today |

Order:

| Sub-step | What |
|---|---|
| 9.1 | 9b, 9c, 9d: the Bars row split, BPM hold and -5 / +5, a frame round Random and Density |
| 9.2 | 9m: the orientation lock |
| 9.3 | 9f: dotted pulses start over with each loop - one lap again |
| 9.4 | 9g: hi-hat Random endless, back and forward. Changes the groove file: version 2, reading version 1 (grooves are saved on the test phone now) |
| 9.5 | 9h, 9i: accents and ghost notes repeat each bar; Random beside each |
| 9.6 | 9j: kick Random |
| 9.7 | 9k: half and double time move only the snare; kicks placed against basic's 2 and 4, a kick under the moved snare left out. In `drum-patterns`, so the looper gets it |
| 9.8 | 9n with 9e: the kit model - presets edited and restored, copy, a load button on each drum's row, narrower drum buttons. In three: 9.8a, b, c |
| 9.9a | Swing (the author, 2026-12-11): `dpg-engine` plays straight ticks later - the 8ths within each quarter, the 16ths within each 8th, from halfway to three quarters through, triplet ticks never - so the generators, the notation's notes and the taps stay on the straight grid. Two amounts in the remote, the groove file and `state.json`; the metronome's 8 and 16 clicks follow; the notation marks the swing. Done (2026-12-17) |
| 9.9b | 9l: the triplet grid, on 12 and 24, no swing - built on the agent's reading of spec question 2, settled with 0.5.0 (the user, 2026-12-17). In two: |
| 9.9b-1 | Done (2026-12-17): `drum-patterns` `Grid` (straight, triplet), carried by the pattern (`with_grid`, `grid`). On triplets accents and base kicks take 8th triplets; extra kicks, ghost notes and kick Random the 16th triplets between, level 1's kick the last before a beat; double time's snare, the hi-hat's и accent and the count's и the third of three. `Groove` takes the grid from its pulse, so the looper gets it |
| 9.9b-2 | Done (2026-12-17): `Parts::grid` from the pulse builds the pattern, and a file opens on its pulse's grid; a pulse onto the other grid drops every tap (`drop_taps`, the counts as the taps left them); kick taps and main hits read on the grid. `dpg-engine` plays a triplet pattern even whatever the sliders say; the snapshot's swing flags are off there, so the sliders say "Nothing to swing" and the notation's swing mark goes. The notation spells a triplet-grid beat with a note halfway as 16th triplets. Spec question 2 now asks the author to hear it |
| 9.9c | Done (2026-12-17): the review's #1 and #14. Konnakol moved from `drum-patterns` into `notation.rs` (the looper doesn't draw it): each group's syllables come from the grid it's written on, so a quarter-triplet bracket with a note left out, a backbeat splitting 4т into 8th triplets and 3/4's last two beats read as drawn. `SyllableName` stands alone; the hard-coded ticks are `NoteValue` and `TICKS_PER_QUARTER`. #19 still waits |

What each touches (planned 2026-12-02). Every sub-step also updates
the spec, both languages' labels and this file.

| Sub-step | Rust | UI | Groove file |
|---|---|---|---|
| 9.2 | `dpg-session`: the lock (`Option<Rotation>`) in the session, a command, the snapshot and `state.json` (serde default) | `MainActivity.kt`: unlocked, the sensor turns the screen; `lock()` keeps the rotation it's in; `BarsRow`: a padlock in the corner | - |
| 9.3 | `drum-patterns`: `hi_hat_pulse` / `hi_hat_random` lose `lap`, the pulse starts at tick 0 each loop; `hi_hat_laps`, `Groove::build_laps` go. Laps go everywhere: `dpg-engine` (engine, remote, rules), `dpg-session` (parts, session, playhead, snapshot, notation), `dpg-play` | `session.ts`, `NotationView`: one pattern | v1, written with one lap; reading v1 keeps `laps[0]` - exactly what 9f plays |
| 9.4 | `dpg-session`: `Set` becomes `History { seeds, index }` (32 at most, the oldest dropped); `HiHatRandom` = a fresh variant, `HiHatRandomBack` / `Forward`, no count | `RandomStepper.vue` (◀ Random 3/7 ▶) in `HiHatMenu` | **v2**: `hits` for `laps`, `hiHatRandom: {seeds, index}` for `hiHatSet`. Reads v1: its N variants become the history, at their exact seeds, the one playing stays. `StateFile` reads its groove the same way |
| 9.5 | `drum-patterns`: `snare` = main hits; `snare_accents` (one bar, repeated) and `snare_accents_random` (per bar, today's); `ghost_notes` repeats one bar on 16ths free in every bar (base kicks differ by bar); `ghost_notes_random`: a count for the phrase, spread evenly, at the ladder's level; `Variants` stays, only to read v1. `Groove` (the looper's) takes the Generate rules. `dpg-session`: modes, histories, commands | `SnareMenu`: accents with Generate and Random; ghosts' Random with its own count | v2, fields added |
| 9.6 | `drum-patterns`: `kick_random`, a count for the phrase on free 8ths and 16ths, never on a snare; replaces base and extra kicks while on, Generate turns it off | `KickMenu`: Random with a count | v2, fields added |
| 9.8a | `dpg-session`: no editor - a file picked or removed, or the fill chosen, changes the saved kit playing and is written at once (`KitFolder::save` on its id). Commands: `copyKit {name}` (the kit playing, files and all, saved as a new kit that then plays), `renameKit {id, name}`; `newKit`, `editKit`, `saveKit`, `cancelKit` go. Snapshot: `editor` goes; `files` - the playing kit's names per drum, and its fill - comes in. A preset playing takes no file yet: Copy first. Shell: `pick_sample` on the kit playing | `SoundMenu`: presets, My kits, then the kit playing - per drum its normal file (the snare's ghost too), Pick and ✕, its fill, Copy, Rename (`NameField`), Delete (two presses). The copy's name in the screen's language, `Rock 2` - the next number free. `KitEditor.vue` goes | - |
| 9.8b | `dpg-session`: `PresetEdits` - a folder a preset edited, `presets/{name}/` beside `kits/`, the same `kit.json` with the preset as its fill. A preset plays its edits over its factory sounds; a file picked while it plays edits it. `restorePresets` deletes them all. Snapshot: `editedPresets`. `state.json` unchanged: it names the preset | `SoundMenu`: an edited preset marked (`Rock *`); **Restore factory presets** under the presets, while any is edited, two presses | - |
| 9.8c | - | `KitPanel`: a load button (40 px) on each drum's row, the crash's too - the picker for that drum's normal file, into the kit playing. 9e: the drum buttons only as wide as "Хай-хет", for the room | - |

Within v2 a field is only added (with a default) or dropped (ignored
on reading), never changed in meaning: grooves the phone saves between
9.4 and 9.6 keep opening, without a v3.

Decided for 9.8 (the user, 2026-12-07): Copy only - a new kit is a
copy of the kit playing, so New kit goes; the load button takes the
normal file, the Sound menu the snare's ghost and removing; Restore
factory presets in the Sound menu; a copy named at once (`Rock 2`) and
renamed any time. Kits saved before 9.8 open as they are: `kit.json`
doesn't change.

Taken: ghost Random at the level Generate reached (9.5, the user not
objecting); kick Random keeps each bar's 1, as base kicks do (9.6, the
user, 2026-12-03).

Done: 9.1 (Stacked / Scrolled at the Bars row's right edge; BPM -5 / -
/ + / +5, each repeating while held - `useHold.ts`, input only; a frame
round Random and Density, in the menu's colour - `MenuPanel`'s `.frame`,
for 9.5 and 9.6's Randoms too), 9.2 (the padlock: `Rotation` and
`rotation_lock` in the session, its snapshot and `state.json` - a state
from before it is held upright; `MainActivity.kt` holds one of the four
ways or turns with the sensor; a launch keeps the lock, as the user
let stand, 2026-12-02).

9.3 (a pulse starts at the pattern's start every loop; laps are gone
from every layer - `Remote::set_pattern`, one pattern in the engine,
the playhead and the snapshot (`hits`, `notation`); the groove file is
still v1, written with one lap, and a file of several opens with the
first, which is what 9f plays), 9.4 (hi-hat Random: `History` in `parts.rs`,
a fresh variant a press, back and forward, the last 32; one
`RandomStepper.vue` for every Random to come. Groove file v2 - `hits`,
`hiHatVariants` - and v1 upgraded on reading, as JSON, before it's
parsed: the first lap, the set's variants at their exact seeds
(`Variants::seed`); `state.json` goes the same way. Every Random
working alike stands, the user not objecting, 2026-12-02), 9.5 (snare
accents and ghost notes: Generate repeats one bar's, on places free in
every bar; Random - one `Random` in `parts.rs` for every part, one
`random` command with a part and a step - gives each bar its own
accents, or a count of ghost notes spread over the whole pattern, its
own count apart from Generate's. The file stays v2, six fields added;
a v2 file from before opens with them off), 9.6 (kick Random:
`kick_random` - each bar's 1 and a count for the whole pattern on any
free 16th, in place of base and extra kicks, which turn it off; its
spread shared with ghost Random in `spread.rs`. Three fields added to
the v2 file), 9.7 (the feel moves only the snare: `snare` writes 2 and
4, every part is placed against them, then `snare_feel` moves the main
hits - a kick under one goes, an accent stays, a ghost note is
replaced. The file is unchanged; a half- or double-time groove saved
before opens with its kicks placed afresh by the new rule. Accents and
ghost notes stay put, as the kicks do - the user, 2026-12-07), 9.8a
(the kit editor is gone: a file, a removal or the fill changes the
saved kit playing - built, saved, then played, or left as it was with
the error. `copyKit` saves the kit playing as a new kit, a preset's as
one with no files; `renameKit` rewrites only `kit.json`. The snapshot's
`files` replaces `editor`; `KitFiles.vue` replaces `KitEditor.vue`.
Without a kit folder no kit is made), 9.8b (a preset takes files as
its edits, in `presets/{name}/` beside `kits/` - `PresetEdits`, sharing
`kit.json` and its writing with saved kits; a preset with no file left
is the factory one again, its folder gone. The session holds every
choice as a kit and where it's kept; `files` is always there, and
`editedPresets` marks `Rock *`. `restorePresets` deletes the folder;
the preset playing goes back with it. `state.json` unchanged), 9.8c
(a load button on each drum's row, the crash's too: `pick_sample` for
the drum's normal file into the kit playing; its error shown under the
rows unless the Sound menu is open. 9e: the drum buttons as wide as the
longest name. The room isn't enough for 40 px tap zones in the drawing
on a 360 px phone - about 34 px - kept so, as the buttons open the same
menus: the user, 2026-12-07), 9.9a (swing: `Swing` in `dpg-engine`, two
places from 0.5 to 0.75, packed in one atomic; the clock plays each
straight tick at its swung frame, out of order if it must - a bitmask
of ticks already played past `next_tick` - and the playhead maps back.
The `swing` command per level; the snapshot's `swing` and its limits;
the groove file's `swing`, left out while straight, so v2 stays and
`state.json` follows. In the Hi-hat menu a slider in the 8 and 16 rows,
between the straight and the triplet, with Reset (straight), Swing (the
triplet, 2/3) and Shuffle (3/4) under it, and "Nothing to swing" under
them while nothing would move (`Swing::moves_with_eighths`,
`moves_with_sixteenths`) - two sliders, both places, Reset and the
caption the user's, 2026-12-17; the notation's swing mark over the
bars).

Also done, from the user's try of 9.1 (2026-12-02): the metronome row
in two lines inside an amber band, its on/off moved to a pair of
toggles under Start - **Drums** and **Metronome**, both on at first,
kept across launches - so the metronome can play alone (`drums_on` in
the engine's mix, the Drums fader keeping its place).

### 10. A code review

Asked for by the user (2026-12-01), after weeks of fast building: keep
the code clean, readable and architecturally right. Every module and
component - crates, shell, UI, styles, scripts - small, with one clear
purpose. No behaviour changes: what's heard and seen stays the same,
the tests stay green.

| Sub-step | What |
|---|---|
| 10a | **The map:** every module and component, its purpose in a line, its size and what it depends on. Whatever can't be said in a line, or depends against the arrows in AGENTS.md, is a finding |
| 10b | **The findings,** ranked, for the user to agree: splits, merges, dead code, duplication, names, doc comments, tests that test nothing |
| 10c | **The fixes,** a commit per finding or a few small ones together |

Done: 10a, 10b (2026-12-03): `.claude/plans/review.md` - the map and 24
findings, with clippy, tests and `vue-tsc` clean. Picked (the user,
2026-12-07): #2 to #19, in the file's order. #1 (konnakol and the
notation disagree on quarter triplets) and #14 (hard-coded ticks there)
go into 9.9, which rewrites that code - a failing test first. #20 to
#24 wait: #20 (keep `dpg-play`) until the looper uses `Groove`.

Done: 10c (2026-12-07), eight commits, #2 to #18 - dead code and narrow
APIs, the session, shell and UI split by job, the clicks in
`dpg-samples`, global CSS, and the UI's wire types generated by ts-rs,
with the count and konnakol sent as names. #19 waits for its files.
#1 and #14 went into 9.9c (2026-12-17).
Then the leftovers the user picked (2026-12-07): #21 (`render_presets`
an example), #22 (each snapshot numbered by the shell, the UI dropping
an older one), #23 (the picker awaited, not waited on), #24
(`MenuHost.vue` holds the menus, small UI tidying). #20 (drop
`dpg-play`) waits for the looper to use `Groove`.

Known already, to check first:

| Where | Why look |
|---|---|
| `dpg-session/src/session.rs` (~800 lines) | Commands, kits, the kit editor, grooves, state - likely a module each |
| `app/src/labels.ts` (~350) | Two languages in one file |
| `app/src-tauri/src/lib.rs` (~350) | Output, file picking, the state's writer and the app's start in one |
| `app/src/App.vue` | The global styles live in a component |
| `KitEditor`, `GroovesMenu`, `KitErrorLine` | A name field and an error line written twice |
| `app/src/session.ts` | Kept in step with Rust by hand; generated types (`ts-rs` or `specta`) would stop drift |
| Step 9's new code | Written last, reviewed with the rest |

### 11. Android release

Signing, an install the author can test, then a store listing.

Done early, at the user's request (2026-11-30): 11a (a draft for the
author - release APK 0.1.0, 8.6 MB, arm64, no audio inside, sent by the
user with a note in Russian that carries the spec's open questions.
The upload key is `C:\Users\pbobylyov\.android-keys\dpg-upload.jks`,
its password in the git-ignored `keystore.properties` - back both up:
a lost key means a new app for every installed copy. Debug builds sign
with it too, so the test phone takes the release on top). A licensed
kit can't be built in for testing (rule 5): the test phone keeps its
saved SSD5 kit across installs, and a CC0 acoustic kit could replace
the Rock stand-in later.

11b (2026-12-01): a second draft, 0.2.0 (versionCode 2000) - all of
step 8 and the feedback's label fixes. Release APK (8.8 MB) and the
Windows setup (2.6 MB, NSIS, unsigned) in the user's Downloads, with
`Прочитай меня 0.2.0.txt`: what's new, step 9's agreed items, what
stays and why, and the spec's four open questions.

11c (2026-12-03): a third draft, 0.3.0 (versionCode 3000) - step 9.1
to 9.6 and the metronome changes. Release APK and Windows setup in the
user's Downloads, with `Прочитай меня 0.3.0.txt`: what's new and the
same four questions.

11d (2026-12-07): a fourth draft, 0.4.0 (versionCode 4000) - 9.7 and
9.8, and the Sound menu's fixes from the phone. Release APK (8.8 MB)
and Windows setup (2.5 MB) in the user's Downloads, with `Прочитай
меня 0.4.0.txt`: what's new and spec question 2, the only one open.

11e (2026-12-17): 0.5.0 (versionCode 5000), no longer called a draft
(the user) - swing (9.9a), the triplet grid (9.9b) and konnakol
following the brackets (9.9c). `DrumPatternGenerator-0.5.0.apk` (8.9
MB) and `-setup.exe` (2.7 MB) in the user's Downloads, with `Прочитай
меня 0.5.0.txt`: what's new only - no questions; what's built stands
and the author's feedback comes when he has some (the user).

11f (2026-12-17): 0.6.0 (versionCode 6000) - notes by hand (step 14):
Edit's squares over the notation, the notation spaced in time, and the
page clear of Android's navigation bar. `DrumPatternGenerator-0.6.0.apk`
(8.9 MB, the upload key's certificate, as 0.5.0's) and `-setup.exe`
(2.7 MB) in the user's Downloads, with `Прочитай меня 0.6.0.txt`:
what's new only.

### 14. Notes by hand

Asked by the author (2026-11-30) and taken up by the user (2026-12-07):
tap to add or remove a note. After 9.9, as the triplet grid decides
where a note may go.

**Decided (the user, 2026-12-07):** a tapped note adds to the generated
pattern, and the settings follow as if the generator had placed it.

How: a tapped note is a **pin** of its part. The part's count includes
it, and the generator places the rest around it - so a pin is a note
the generator was told to keep until the part is made afresh (rule 1),
not an edit laid over the result. A note tapped away is a pin too: a
place the generator must leave empty, the count one less.

| Tapped | Joins | The setting |
|---|---|---|
| Snare, full, off the main hits | Accents | Generate: +1, at that place in every bar (it repeats them). Random: +1 in that bar |
| Snare, ghost | Ghost notes | Generate: +1 a bar, in every bar. Random: +1 for the pattern, in that bar |
| Kick on an 8th | Base kicks | +1 in that bar (rule 2) |
| Kick between the 8ths | Extra kicks | +1 in that bar (rule 2); Random: +1 for the pattern |
| Snare main hit, any hi-hat | - | No count to follow: a plain edit, the part marked `Hi-hat *`, cleared by its Pulse, Feel or Random |

About 1.5 times 9.8, in four:

| Sub-step | What |
|---|---|
| 14a | Done (2026-12-10): `drum-patterns` `Pins` - ticks tapped in and tapped away; each counted generator (accents, ghost notes, base, extra and Random kicks) takes them and places the rest around them. The looper's way in, `Groove`, passes none and is unchanged |
| 14b | Done (2026-12-10): `dpg-session` `Taps` and the `note` command (`{instrument, tick, kind}`, `kind: null` takes it away): pins per counted part, edits for the rest, the counts following (`Parts::shown`, the menus' setters). Kept in the groove file's `parts.taps` - left out while empty, so v2 stays - and so in `state.json`; tests |
| 14c | Done (2026-12-17): the notation spaces every bar in even columns, a step of the groove's finest note (8ths, or 16ths once it has one or **16** asks), each note in the middle of its column and the drums' lines a column apart (`drawBar`'s `step`). Room over the notes: stems and an accent mark always (drawn on the beam, VexFlow's sits a staff space higher), the crash and triplet brackets only where the groove has them (the user: less space under the count). **Edit** (was Notes), in a row under the notation, lays see-through squares over the notes - every bar, nothing moving (the user: right on the notes, exact squares, thin lines, notes their old size, a switch near them, never an accidental tap). A tap cycles the kind (questions 4 and 5 below). Squares follow the notes' spacing: about 46 px for 8ths on a phone, 23 px for 16ths (the user's call). The snapshot's `noteStep` gives the step. On Android the page now pads for the system bars, which `MainActivity` reports (`DpgInsets`): the web view's safe-area insets cover only the camera, so the navigation bar hid the bottom of a menu |
| 14d | Done (2026-12-10): the snapshot's counts are the menus' (`menu_counts`; `BarCount {low, high}` for accents, base and extra kicks), `CountStepper` shows a range (`2–3`), the accents a range beside their buttons; a drum with plain edits marked `*` on its button and menu title. The user's calls: - and + on a range move every bar by one; Generate takes the count most bars have, the higher of a tie |

Decided (the user, 2026-12-07), as rules for 14a and 14b:

1. **Generate or Random on a part with pins** makes the part afresh,
   with no tie to the one before: its pins go - tapped in and tapped
   away alike. The count stays as the taps left it, a setting like any
   other.
2. **A kick tapped into one bar** changes that bar only; the menu shows
   the bars' counts as a range (`2-3`) once they differ.
3. **A count lowered below its pins** (3 tapped, the menu set to 2):
   the latest pin goes.

How taps work (14a, 14b - the agent's choices, for the user to check):

| Case | Rule |
|---|---|
| The first tap | Pins the whole groove: every counted part keeps the notes it plays as pins, its count at zero. A tap then moves nothing else - without it, a pin would shift the parts placed around it |
| A menu's count | The count plus its pins - what `shown` gives, a range for a part each bar keeps. More adds notes around the pins; fewer takes from the count, then the latest pins (rule 3) |
| Where a tap goes | Snare accent: Accents. Snare ghost off the main hits: Ghost notes. Kick: base (on an 8th), extra (between) or kick Random's. Generate's accents and ghosts repeat, so a tap there changes every bar |
| Plain edits | The hi-hat; the snare's main hits; a normal snare off them; a ghost on a main hit's place. Pulse, Density and hi-hat Random clear the hi-hat's; Feel clears those on the main hits |
| Generate, Random | Make their part afresh, its pins gone, its count as they left it (rule 1). A range gives the count most bars have, the higher of a tie (the user, 2026-12-10) |
| Kicks and the feel | A pinned kick stays under the moved snare of half or double time; a kick not pinned still gives way (9k) |
| Kick Random's 1s | Not counted: one tapped away stays empty and the count stays |
| Bars | Taps in the bars kept stay; bars added repeat the bars there before |

Decided (the user, 2026-12-17), for 14c:

4. **Where to tap:** an edit grid, a row a drum, a column a step, 40 px
   each - a 16th across a phone's bar is about 20 px, too small to hit
   on the notes as drawn.
5. **What a tap places:** the next kind in a cycle, as step sequencers
   do - not a long press for the kind.

### 17. A second code and plan review

Asked for by the user (2026-12-18), before the UI/UX session reshapes
the screen: since step 10's tidy-up (`ca7377a`), 25 commits and about
5,200 lines changed (9.9, 11, 14), much of it built fast. Same rules as
step 10: no behaviour changes, the tests stay green.

| Sub-step | What |
|---|---|
| 17a | **The code:** step 10's map brought up to date, then every module and component checked against AGENTS.md - the crate boundaries, the audio thread, sibling tests, no timing in TypeScript, 40 px, capital labels. Each one-line purpose that no longer holds, each duplicate, dead path, weak test or stale doc comment is a finding |
| 17b | **The plan and docs:** PLAN.md is about 900 lines, most of it done steps - what's done moves to README and the docs (AGENTS.md: PLAN holds what's left), each step's leftovers and *Open decisions* checked for what is still open, `docs/spec.md` checked against the app |
| 17c | **The findings,** ranked in `.claude/plans/review-2.md`, for the user to pick |
| 17d | **The fixes,** a commit per finding or a few small ones together |

Known already, to look at first:

| Where | Why look |
|---|---|
| `app/src/notation/drawBar.ts`, `NotationView.vue` | Rewritten several times in one day for 14c: its constants, the headroom rule, what is left from the earlier designs |
| `dpg-session/src/taps.rs` (~590), `groove_file.rs` (~560), `snapshot.rs` (~510) | The biggest modules now |
| `MainActivity.kt`, `main.ts`, `base.css` | The insets bridge (11f) - Kotlin, JS and CSS in step |
| Step 10's #19 and #20 | Still waiting: is either due now? |

Done: 17a-17c (2026-12-18): `.claude/plans/review-2.md` - the map
brought up to date, PLAN and the spec checked, 13 code findings and 4
for the plan and docs, with fmt, clippy, 534 tests, `cargo doc` and
`pnpm build` clean. Two change behaviour and wait for the user: #1 (a
note the generator placed, tapped away, becomes an edit and the count
stays - confirmed) and #2 (accents past 4 show nowhere).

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
needs scrolling to reach (9o, the user's call - open again here); the
Sound menu has grown long; the status bar covers the page when
scrolled; the kit drawing's taps (about 34 px since 9.8c).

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

In looper-pedal's step 14.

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
| 16c | **The setup:** store listings (text, screenshots, a short video, in English first), the price or the unlock in the app, the payout |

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
  (the user, 2026-11-30). `render_presets` writes them to `samples/`.
- Recording samples inside the app (needs the mic and an input stream -
  the looper knows how).
- Time signatures other than 4/4 - the model allows them from step 2;
  the rules and the UI come later. The user's idea (2026-12-17): the
  grid as a row of cells - a quarter or an 8th each, swinging its
  second hit - so 7/8 is seven 8th cells.
- Desktop builds - free with Tauri, useful for the looper's users. A
  first Windows draft (0.1.0) went with the Android one: `pnpm tauri
  build` makes an MSI and an NSIS setup, unsigned, so SmartScreen warns
  ("More info", "Run anyway") until we sign them.
- MIDI export.
