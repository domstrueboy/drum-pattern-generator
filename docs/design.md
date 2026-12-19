# Design

How the app works and why, where the code alone doesn't say it. What
the app does is [spec.md](spec.md); what's left to build is
[PLAN.md](../PLAN.md). Moved here from PLAN's done steps (2-14) in step
17; git keeps the history.

## The audio thread

| What | How | Why |
|---|---|---|
| Continuous values (BPM, faders, solo, mute, Bar skip, crash, swing) | Atomics, read once a block | No lock in the audio path |
| A pattern or a kit | Built whole off the audio thread, sent through an `rtrb` queue, swapped in between blocks, the old one sent back to be freed | Nothing allocated or freed in the callback; a counting allocator fails a test if it is |
| Several queued | The newest wins; one not taken yet waits in the `Remote` | The first tick never plays a stale pattern |
| A replaced kit | Voices still ringing finish on it; up to 4 kits held | No cut-off tails |
| Voices | 32, plus 8 fading; when full, the oldest fades out in 5 ms; Stop fades all and drops hits not started | Fixed size: no allocation |
| Mixer | Squared fader taper; gains slide across a block | No clicks on a fader move |
| The position | The tick being heard: the block's start less the output's latency, reported per callback | The playhead and the kit's lights match what's heard, Bluetooth too |

The UI shows the position through `Glide` (`dpg-session`): it carries
the engine's per-block report on at the tempo, never back, so the line
moves smoothly between reports.

## The output (`dpg-hal`)

- Opens the default output; any format, converted to `f32`; clipping
  once, on the way out. A lost device (a phone call takes it) is opened
  again on the next command; `Session::reconnect` carries every setting
  over, stopped, and makes the kit afresh at the new rate.
- On Android: cpal's `realtime` feature and a fixed 256-frame buffer -
  see *Android* below.
- `MockOutput` lets tests pull frames as a device would.

## Time

- **12 ticks a quarter** (48 a bar in 4/4): the smallest grid holding
  16ths, every triplet and both dotted values. `Clock` rounds each tick
  from an exact anchor, so it plays once whatever the block sizes; a
  tempo change re-anchors, and the beat carries on. BPM (30-300) counts
  the time signature's beat.
- **Swing** (`dpg-engine/src/swing.rs`): the generators, the notation
  and the taps stay on the straight grid; the clock plays a straight
  tick later - the 8ths within each quarter, the 16ths within each 8th,
  from 0.5 to 0.75 of the pair, the ticks between in proportion. A tick
  may then play after later ones, so the clock keeps a 64-tick bitmask
  of those played ahead. Triplet ticks never move, and on the triplet
  grid nothing swings. The playhead maps the swung position back, so a
  note lights as it sounds.
- **The grid** (`drum_patterns::Grid`): a triplet pulse puts the whole
  groove on 8th and 16th triplets; any other pulse leaves it straight.
  The pattern carries its grid; a pulse onto the other grid drops every
  tap (their places are gone).

## Playback rules

All counted in bars of playback, not of the pattern, and shared:
`dpg_engine::hits_at` is what plays at a tick, used by the engine and by
the session's kit lights, so the two can't disagree.

| Rule | How |
|---|---|
| Start | Always from the top. A new pattern plays at once, from the same place in the bar |
| Bar skip | Silences the drums and the crash, never the metronome |
| Crash | On a bar's first beat by its rule, unless the pattern has one there; a solo silences it |
| Dotted hi-hat | Starts over with each loop of the pattern (one lap) |
| Metronome | Clicks on playback ticks, so it goes on through Bar skip. 2 kHz on the bar's first beat, 1 kHz on the others, subdivisions 8 dB down; a subdivision off the grid plays beats only. Its 8 and 16 clicks swing with the groove |
| Tap tempo | Whole BPM from the last 4 gaps; a 2.5 s pause or a 40% change starts afresh |
| Drums off | Silences every drum; the metronome and the time go on |

## Sounds (`dpg-samples`)

A file's bytes (Android gives a content link, not a path) to a
ready-to-play mono `f32` sound, all off the audio thread:

| Stage | What |
|---|---|
| Decode | WAV, FLAC, MP3, M4A (Symphonia), to mono at the file's rate; over 10 s is refused |
| Resample | To the device rate (rubato's `Fft`), its delay taken off so a hit stays on time |
| Trim | From 1 ms before the hit (-40 dB below the peak) to where the ring falls to -60 dB |
| Level | A user's kit levelled as one, so it keeps its recorded balance (levelled a drum at a time, the SSD5 hi-hat came out 16 dB louder than the snare). Presets stay as made |
| Hit kinds | Accent / normal / ghost at 0 / -4 / -14 dB from one sample; with a ghost sample, it plays at the normal gain |

The presets (Rock, Hip-hop, Electro, Jazz, Metal) and the six metronome
sounds are synthesized at the output's rate (`presets.rs`, `clicks.rs`
on `dsp.rs`), so nothing licensed ships. `render_presets` (an example)
writes them to `samples/` to judge by ear.

## Kits on disk

- A kit is a folder: `kit.json` naming copies of its files
  (`snare-ghost.wav`), so the originals may go (`kit_files.rs`). Written
  beside, then renamed: the old copy stays until the new one is whole.
- Saved kits in `kits/{id}/`; a damaged one is left out of the list.
  Edited presets in `presets/{name}/`, the same format with the preset
  as its fill; a preset with no file left is the factory one again, its
  folder gone. Restore deletes `presets/`.
- Every change is kept at once: built, saved, then played - or left as
  it was, with the error. A new kit is a copy of the kit playing.
- Only the snare takes a ghost file (the user, after the first kit).

## The groove (`dpg-session`)

- **Parts:** each part keeps its own seed, so Generate or Random on one
  part moves only the parts placed around it. Built in order: snare and
  accents, base kicks, extra kicks, ghost notes, then the feel moves the
  main hits, the hi-hat goes on top, and the taps last.
- **Generate** climbs a difficulty ladder (each level opens places, and
  a variant uses at least one new one); a new count starts it again.
  **Random** keeps a history of the last 32 seeds, back and forward.
- **The feel** moves only the snare: every part is placed against 2 and
  4, then the main hits move - a kick under one goes, an accent stays, a
  ghost note is replaced.
- **The groove file** (`groove_file.rs`, version 2) keeps the hits as
  they play, not only the seeds - `rand` may change its generator - with
  every menu's choice, bars, Bar skip, crash, swing, BPM and the taps.
  A file is checked whole before it changes anything. Version 1 is
  upgraded as JSON before it's parsed. Within v2 a field is only added
  (with a default, left out while empty) or dropped, never changed in
  meaning: no v3 for a new setting.
- **The open groove:** the saved groove last opened or saved, kept as
  the session packed it then. *Changed since saved* is the groove packed
  now against it, so stepping Random away and back reads unchanged.
- **`state.json`:** the groove plus the open groove's id, metronome,
  mixer, kit choice, theme, view and settings, written a second after a
  change, whole, only when it differs. A launch brings back what checks
  out and never starts playing; the open groove is packed from its file
  again, so a launch still knows whether it changed.

## Notes by hand (`taps.rs`)

A tapped note is a **pin** of the part its place and kind belong to:
the part's count includes it and the generator places the rest around
it. The rules from the spec (*Notes by hand*), and how they're met:

| Case | Rule |
|---|---|
| Every tap | First pins the whole groove: each counted part playing keeps the notes it plays as pins - those a raised count placed since the last tap too - its count at zero. So a tap moves nothing else |
| A menu's count | Its count plus its pins (`shown`), a range for a part each bar keeps. More adds notes around the pins; fewer takes from the count, then the latest pins |
| Where a tap goes | Snare accent: Accents. Ghost off the main hits: Ghost notes. Kick: base (on the grid's 8ths), extra (between) or kick Random's. Generate's accents and ghosts repeat, so a tap there changes every bar |
| Plain edits | The hi-hat; the snare's main hits; a normal snare off them; a ghost on a main hit's place. Pulse, Density and hi-hat Random clear the hi-hat's; the feel clears those on the main hits |
| Generate, Random | Make their part afresh: its pins go, its count as they left it; a range gives the count most bars have, the higher of a tie |
| Kicks and the feel | A pinned kick stays under the moved snare; a kick not pinned still gives way |
| Kick Random's 1s | Not counted: one tapped away stays empty (an `off` pin) and the count stays |
| Bars | Taps in the bars kept stay; bars added repeat the bars before |

`drum_patterns::Pins` is the generators' side: notes tapped in and
places kept empty. The looper's way in, `Groove`, passes none.

## Notation

- Spelled in Rust (`notation.rs`), drawn by VexFlow (5.0.0, pinned;
  Bravura bundled, so no network). Each beat on the coarsest grid that
  holds its notes - 16ths, 8th triplets, 16th triplets, or 12:8 32nds
  for 16ths and 8th triplets together; two beats on the quarter-triplet
  grid share one bracket. A note lasts to the next one inside its beat;
  rests split where the beat divides; nothing is tied across beats.
- Konnakol is read from each group's grid, so it always agrees with the
  brackets drawn. It lives in the session, not `drum-patterns`: the
  looper doesn't draw it.
- Spaced in time: even columns a step of the groove's finest note, each
  note in the middle of its column, the drums' lines a column apart, so
  Edit's squares lie on the notes and nothing moves when it opens.

## The UI (`app/src`)

The layers and their rules are in AGENTS.md (*UI*). How the parts that
aren't plain work:

- **A press decided on movement.** `useHold` (BPM's buttons) steps at
  once only for a mouse; a finger waits until it lifts or holds still,
  and moving more than 10 px is a scroll, not a press.
  `useLevelDrag` (the part buttons): past 8 px vertically it's a level
  slide, 150 px for 0-100 %, sent as the finger moves; a tap opens the
  sheet, from the click only, so a slide never opens it.
- **`useNav`** keeps the tab, the sheet and Edit, and decides what Back
  closes; a sheet belongs to its screen and closes with it.
- **The bar on screen** in one line is read from the notation's scroll;
  the bar playing from the playhead.

## Android

From the step 1 spike (branch `spike/tauri-android`, kept, never merged)
and the phone builds since.

| Finding | Consequence |
|---|---|
| AAudio needs API 26; Tauri's default minSdk 24 fails to link `-laaudio` | `bundle.android.minSdkVersion: 26` |
| cpal asks for AAudio's low-latency mode only with its `realtime` feature; without it output lagged 0.3-0.5 s | `dpg-hal` enables `realtime` |
| AAudio's default buffer is its whole capacity (2048 frames, 43 ms); a fixed 256-frame request keeps 512 | A fixed buffer on Android; 43 ms total, 0 xruns |
| The rest is the phone's fast-mixer path: its MediaTek driver refuses MMAP for the speaker | 43 ms is the floor on this phone's speaker; it matters only for live pads, which the spec doesn't have |
| Output latency is reported per callback | The playhead and the lights subtract it, so they match what's heard on any output |
| Picking a file: the dialog plugin returns a `content://` URI; the fs plugin reads it from Rust | No storage permission, no JS file access. A link from the picker's search or recent files carries only an id, so the name is asked of the content resolver (`android_name.rs`) |
| Playback survived a locked screen without a foreground service on the test phone | Other vendors' battery savers may still stop it (*Later* in PLAN) |
| The test phone's screen is 369 CSS px wide, about 353 inside a row's padding | Rows are laid out for it |
| Edge to edge, the web view's safe-area insets cover only the camera | `MainActivity` reports the system bars' room (`DpgInsets`, CSS px); `main.ts` sets `--bar-*`; `base.css` pads by the larger of the two |
| Rotation | `DpgOrientation`: the padlock holds one of four rotations or lets the sensor turn the screen |
| Back | `MainActivity` asks the page first (`window.dpgBack`, set by `useBackButton`): a sheet, Edit or a screen to close says so, and only `false` leaves the app |
| `tauri android build/dev` symlinks the library into `jniLibs`, which Windows refuses without Developer Mode | Turn it on, or copy the `.so` (README) |
