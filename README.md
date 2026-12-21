# Drum Pattern Generator

A phone app for drummers and anyone learning the kit: generate a groove,
read it, hear it, practise it. The groove on one screen, as simple as a
metronome. Android first, iOS later.

**Status:** 0.7.0, on Android and Windows. What's left is in
[PLAN.md](PLAN.md); how it works is in [docs/design.md](docs/design.md).

What the app does now:

- Four screens - Pattern, Sound, Grooves, Settings - over a dashboard
  with the tempo, Tap tempo, Start and the Drums and Metronome switches.
- A groove in notation (VexFlow), stacked or in one line, with the
  count, the note values and konnakol, a playhead, and which bar is on
  screen.
- A part bar: a tap opens a part's sheet, a slide sets its level. The
  hi-hat's pulse (straight, triplet, dotted), swing and accents; the
  snare's feel, accents and ghost notes; base, extra and Random kicks -
  Generate harder each press, Random with back and forward; the crash;
  the metronome's pulse and six sounds.
- **Edit** (✎): a grid over the notes to tap them in and away, the
  counts following.
- The Bars row: the length, Bar skip (its variants in a sheet), the view.
- Five synthesized kits, each editable and restorable, and kits of your
  own: Copy the kit playing, load a drum's sound in its sheet, solo and
  mute.
- Saved grooves, with the open one and whether it changed since; the
  screen as it was at the next launch; eight themes, dark and light;
  Russian or English; portrait and landscape with a rotation lock;
  Android's Back.

To run the app on a desktop: `pnpm install`, then `pnpm tauri dev`, in
`app/` from a Windows terminal. `pnpm test` there runs the UI's tests.

To listen on a desktop: `cargo run -p dpg-play -- <kit folder>`, then
`?` for the commands. The kit's file names are in
`crates/dpg-play/src/kit.rs`.

- [docs/spec.md](docs/spec.md) - what the app does, rule by rule
- [docs/design.md](docs/design.md) - how it works, and why
- [docs/spec-original-ru.md](docs/spec-original-ru.md) - the original
  description, as written
- [docs/mockup.html](docs/mockup.html) - the author's prototype, open
  in a browser
- [AGENTS.md](AGENTS.md) - conventions for anyone (or any agent) writing code here

## Shape

A Rust core under a Tauri 2 shell with a Vue UI. All audio is Rust, on
its own real-time thread; the web view draws and sends commands.

```
crates/
  drum-patterns   pattern model + generator rules - pure, shared with the looper
  dpg-samples     decoding, resampling, trimming, kits, synthesized sounds
  dpg-engine      voices, scheduler, mixer, metronome, bar skip
  dpg-hal         the cpal output backend + a mock for tests
  dpg-session     the screen's state and every command - the app's logic
  dpg-play        a terminal player for listening on a desktop - dev only
app/              Tauri shell (src-tauri, crate dpg-app) + Vue UI
```

The generator is a crate of its own so that
[looper-pedal](https://github.com/domstrueboy/looper-pedal)'s drum
machine can use it too.

## Windows installers

`pnpm tauri build` in `app/` makes an `.msi` and a setup `.exe` under
`target/release/bundle/`. They aren't signed yet, so Windows SmartScreen
warns before the first run.

## Building for Android (Windows)

Build from a Windows terminal, not WSL: `node_modules` holds the Windows
build of the Tauri CLI.

| Tool | Version | Where |
|---|---|---|
| JDK | Temurin 21 | `JAVA_HOME` |
| Android SDK | command-line tools, platform 36, build-tools 36.1 | `ANDROID_HOME` |
| NDK | 29 | `NDK_HOME` |
| Rust target | `aarch64-linux-android` | rustup |

`pnpm tauri android dev` / `build` link the Rust library into the
Android project with a symlink, which needs Windows Developer Mode
(Settings > System > For developers). Without it, copy
`target/aarch64-linux-android/debug/libdpg_app_lib.so` to
`gen/android/app/src/main/jniLibs/arm64-v8a/` and run
`gradlew assembleArm64Debug -x rustBuildArm64Debug` in `gen/android`.
For a release, the same with `release` and `assembleArm64Release -x
rustBuildArm64Release`.

**Signing.** Debug and release builds are both signed with the upload
key, so a phone moves between them without uninstalling. The key lives
outside the repo; `gen/android/keystore.properties` (git-ignored) names
it:

```properties
storeFile=C:\\path\\to\\upload.jks
keyAlias=upload
password=...
```

Without that file, builds sign with Android's debug key. **Back up the
key and its password:** a lost key means a new app for every installed
copy.

## Releases

Each one an APK (arm64) and a Windows setup, sent to the author with
`Прочитай меня <version>.txt`: what's new.

| Version | Date | What's new |
|---|---|---|
| 0.1.0 | 2026-11-30 | The first: the whole screen, presets, kits of your own, the kit drawing, themes |
| 0.2.0 | 2026-12-01 | Saved grooves and settings, the screen as it was at launch, label fixes |
| 0.3.0 | 2026-12-03 | The author's first feedback: BPM by 5 and held, the rotation lock, Random back and forward, accents and ghost notes repeated, kick Random |
| 0.4.0 | 2026-12-07 | Half and double time move only the snare; presets edited and restored, Copy, a load button on each drum's row |
| 0.5.0 | 2026-12-17 | Swing, the triplet grid, konnakol following the brackets |
| 0.6.0 | 2026-12-17 | Notes by hand: Edit's grid over the notation, spaced in time |
| 0.7.0 | 2026-12-19 | The UI rebuilt: tabs over a dashboard, a part bar with sheets, Sound and Grooves screens, the Bars sheet, Back |
| 0.8.0 | 2026-12-21 | The UI polished: a flat look in softer colours, Edit as one button, sheets closed by a swipe, a Crash level, Settings' Corners, the kit in the theme's colours, an app icon |
