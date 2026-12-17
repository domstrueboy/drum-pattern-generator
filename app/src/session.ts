// The commands and snapshot of `dpg-session`, as they cross to the UI.
// The types come from Rust: `cargo test -p dpg-session` writes them to
// generated/session.ts. This file names them as the UI reads them.

import type { Rotation } from "./generated/session";

export type {
  AppSnapshot,
  ChannelView as ChannelState,
  ClickSoundName as ClickSound,
  Command,
  CrashName as Crash,
  Event as NoteEvent,
  Fader,
  FilesView,
  FeelName as Feel,
  Group as NoteGroup,
  GroovesError,
  HiHatAccentsName as HiHatAccents,
  InstrumentName as Instrument,
  KindName as Kind,
  KitEntry,
  KitError,
  Language,
  Layer,
  Lit,
  Notation,
  Playhead,
  PresetName as Preset,
  PulseName as Pulse,
  RandomPart,
  RandomStep,
  RandomView,
  Rotation,
  SamplesView as SamplesState,
  Snapshot as SessionState,
  SubdivisionName as Subdivision,
  SwingNotes,
  SwingView as SwingState,
  SyllableName as Syllable,
  Theme,
  View,
} from "./generated/session";

/** Which way up the screen is, in the order Android numbers them. */
export const ROTATIONS = [
  "portrait",
  "landscape",
  "reversePortrait",
  "reverseLandscape",
] as const satisfies readonly Rotation[];

/** The instruments with their own buttons, top to bottom. */
export type DrumInstrument = "hiHat" | "snare" | "kick";
