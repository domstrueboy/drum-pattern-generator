# Drum Pattern Generator - AI Coding Assistant Guide

Project-specific conventions that can't be inferred from code alone.
Adapted from looper-pedal's; where they agree, keep them agreeing.

## Architecture

```
app             Tauri 2 shell (src-tauri) + Vue 3 / TypeScript UI
dpg-session     the screen's state and commands, driving the engine (no tauri)
dpg-engine      voices, scheduler, mixer, metronome, bar skip, swing (no cpal)
dpg-samples     decode, resample, trim, kits, synthesized sounds (no cpal)
dpg-hal         audio output devices and streams, plus a mock (no patterns)
drum-patterns   pattern model + generator rules (no audio, no UI, no I/O)
dpg-play        dev tool: a terminal player with a local kit (never shipped)
```

Dependency direction: app -> session -> engine, samples; app/play ->
engine -> samples, hal; app/play -> hal too, to open the output; anything
may use `drum-patterns`, and it uses nothing of ours.

**Hard boundaries** - never cross:
- `cpal` types only in `dpg-hal`.
- `tauri` types only in `app/src-tauri`.
- `drum-patterns` has no audio, UI, file or platform dependency: the
  looper depends on it as it is.
- The UI is a view: it renders state it is given and sends commands. No
  timing in TypeScript - what sounds when is decided in Rust.

## Conventions

### Rust

| Item | Pattern | Example |
|---|---|---|
| Crate | kebab-case, `dpg-*` for app crates | `dpg-engine` |
| Module file | `snake_case.rs` | `ghost_notes.rs` |
| Type | PascalCase | `Pattern`, `HiHatPulse` |
| Function / method | snake_case | `generate()`, `set_bpm()` |
| Constant | UPPER_SNAKE_CASE | `TICKS_PER_BAR` |
| Test file | `{name}_tests.rs` | `snare_tests.rs` |
| Test function | snake_case, scenario | `half_time_puts_snare_on_three` |

**Tests** - sibling files only, never inline:
```rust
#[cfg(test)]
#[path = "snare_tests.rs"]
mod tests;
```
Test files use `use super::*;`.

**Randomness is seeded.** Every generator takes its RNG or seed from the
caller, so a test can pin a result and a groove can be reproduced.

### UI

Vue 3 `<script setup>` + TypeScript, Vite, pnpm, vitest. Components
PascalCase (`PartBar.vue`), composables `useThing.ts`, tests in sibling
files (`pulse.test.ts`). Every label starts with a capital letter (the
spec asks for it). Sizes for touch: nothing tappable under 40 px,
except where the spec records the user's call (Edit's squares).

| Layer | Folder | Rule |
|---|---|---|
| Domain | `domain/` | Pure TS, no Vue: `parts.ts`, `pulse.ts`, `look.ts`, `notation/` |
| Stores | `stores/` | `useSession` (the snapshot, `send`, `useSessionState()`), `useNav` (tab, sheet, Edit, what Back closes) - the only UI state outside a component |
| Composables | `composables/` | One element's behaviour: `useHold`, `useLevelDrag`, `useConfirm`, ... |
| Controls | `ui/` | Props in, events out: `ChoiceRow`, `Stepper`, `CountRow`, `RandomFrame`, `Slider`, `Field`, `Frame`, ... |
| Pieces | `pattern/`, `sheets/`, `screens/` | Read the session with `useSessionState()`, send commands |
| Shell | `shell/` | `AppShell`, `Dashboard`, `TabBar`, `Sheet`: the layout |

1. **Controls never send.** A `ui/` component emits; the piece using it sends.
2. **One way to read the session:** `useSessionState()`. No snapshot passed down as a prop.
3. **One owner of the UI's own state:** `useNav`. No other module-level ref.
4. **No `:deep()`.** A shared look is a component (`Field`, `Frame`), not a class reached into.
5. **The shell owns the layout.** Only `shell/` knows portrait from landscape; it tells a piece what it needs (`fit`).
6. **Colour tokens say what they mean**, each defined for dark and light themes in `tokens.css`: `--chosen` an option picked; `--on` amber, a switch on and what plays; `--on-fill`/`--on-ink` a switch on, filled; `--start`, `--stop` Start and Stop (`--stop` a mute too); `--hi-hat`, `--snare`, `--kick`, `--crash` a part's colour, which its button gets as `--part`; `--hi-hat-fill`/`--hi-hat-ink` and the like a part whose sheet is open; `--ink` the notation's ink (stems, beams, rests, the snare), `--count` its strong text. A token isn't borrowed for something else: a new meaning gets a new token.
7. **Flat:** corners follow Settings' Corners through three tokens in `base.css` - `--radius` (a button, a field), `--panel-radius` (a panel), `--round` (a part button, a switch); no decorative border or shadow. Active is a fill (`--chosen`, `--on-fill`, a part's `--hi-hat-fill` and the like), soft: a step into the background on dark, a tint with deep ink on light (`--start`/`--start-ink`, ...), never a raw bright colour; a group is a tinted panel (`Frame`). Lines stay only where they carry meaning: Edit's grid, Bar skip's □, the notation's line between bars.

### Doc comments

Prose, explaining *what* and *why*, not *how*. `//!` for modules, `///`
for items. Module docs 2-4 lines. Inline comments only when the "why"
isn't obvious.

## Style

- **Be short.** If a sentence can be cut without losing meaning, cut it.
- **Prefer tables over prose** for structured info.
- **Code speaks for itself.** Explain *why*, not *what*.
- **No hedging.** State what's correct.

## Rules (Non-Negotiable)

1. **Audio thread**: no allocation, no locks, no blocking, no I/O. Bounded work only.
2. **Thread boundary**: UI -> audio via atomics or a lock-free ring buffer. No mutex in the audio path.
3. **Samples are `f32`** above the device layer, full scale at +/-1.0. Clipping happens once, on the way out.
4. **Sounds load off the audio thread** - decoded, resampled and trimmed on a worker, then handed over whole.
5. **Licensed audio never enters the repo, the app bundle or a shared build.** Local kits live in `samples/` (git-ignored). Tests use generated audio.
6. **Tests in sibling files**, never inline.

## Working Process

The agent follows it, the user controls it.

1. **Plan first.** The user defines the feature. The agent splits it into steps before writing code.
2. **One step at a time.** Implement one step, then pause.
3. **Describe what changed** - what was done, not what is planned. Build and test before reporting.
4. **Commit message.** Suggest one: a summary line focused on *why*, then a short paragraph if needed.
5. **The user commits.** The agent never runs `git add`, `git commit` or `git push`.
6. **End with "Your turn":** what the user does next - review, commit, test on the phone, decide, ask the author.
7. **Fixes first.** Requested changes go into the same step.

## Plan and spec

- `PLAN.md` is the single source of truth for what's left to build: ordered steps, open decisions. What's done goes to README and the docs.
- `docs/spec.md` is what the app does. When the prototype and the spec disagree, the spec wins; when the spec is unclear, the question goes to its *Open questions*, not into a guess in code.
- Session plans go in the agent's own ignored dir (`.claude/plans/` etc.).
