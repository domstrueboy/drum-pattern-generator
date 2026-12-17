# Drum Pattern Generator

A phone app for drummers and anyone learning the kit: generate a groove,
read it, hear it, practise it. One screen, as simple as a metronome.
Android first, iOS later.

**Status:** the shell is decided - a throwaway spike (branch
`spike/tauri-android`) played a sample-exact loop on the test phone.
Done: `drum-patterns` (every generator rule), `dpg-samples` (audio
files to kit sounds), `dpg-hal` (the output) and `dpg-engine` (playing a
groove: metronome, tap tempo, bar skip, crash, mixer) and the first
real UI - `app/` shows the screen in portrait and landscape with the
groove in notation (VexFlow) and a playhead, through `dpg-session`,
which holds every command the screen sends. Sounds are in - six metronome
sounds, five synthesized kit presets and kits of your own (Sound,
New kit) - and the look: a kit drawing that lights up as it plays and
opens each drum's menu, Tap tempo blinking in time, and four dark and
four light themes (Settings). Then saved grooves and settings, swing
and triplets, and notes by hand: **Notes**, under the notation, lays a
grid over it to tap notes in and away. What's left is in [PLAN.md](PLAN.md).

To run the app on a desktop: `pnpm install`, then `pnpm tauri dev`, in
`app/` from a Windows terminal.

To listen on a desktop: `cargo run -p dpg-play -- <kit folder>`, then
`?` for the commands. The kit's file names are in
`crates/dpg-play/src/kit.rs`.

- [docs/spec.md](docs/spec.md) - what the app does, rule by rule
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
  dpg-samples     decoding, resampling, trimming, kits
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

Without that file, builds sign with Android's debug key.
