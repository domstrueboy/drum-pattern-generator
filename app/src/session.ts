// The commands and snapshot of `dpg-session`, as they cross to the UI.
// Kept by hand in step with crates/dpg-session (command.rs, snapshot.rs).

import type { Theme } from "./look";

export type Pulse = "4" | "8" | "16" | "4t" | "8t" | "16t" | "4." | "8.";
export type Subdivision = "4" | "8" | "8t" | "16";
export type ClickSound = "click" | "ableton" | "cowbell" | "clave" | "bongo" | "electronic";
export type Feel = "basic" | "half" | "double";
export type Preset = "rock" | "hipHop" | "electro" | "jazz" | "metal";
export type HiHatAccents = "off" | "beats" | "offbeats";
export type Instrument = "crash" | "hiHat" | "snare" | "kick";
/** Where the crash plays, in bars of playback. */
export type Crash = "never" | "once" | { every: number };
export type Kind = "accent" | "normal" | "ghost";
export type View = "stacked" | "scrolled";
export type Fader = "drums" | "metronome" | Instrument;
export type Layer = "normal" | "ghost";
export type Language = "phone" | "english" | "russian";
/** Which way up the screen is, in the order Android numbers them. */
export const ROTATIONS = ["portrait", "landscape", "reversePortrait", "reverseLandscape"] as const;
export type Rotation = (typeof ROTATIONS)[number];

export type Command =
  | { type: "startStop" }
  | { type: "bpm"; bpm: number }
  | { type: "nudgeBpm"; by: number }
  | { type: "tap" }
  | { type: "metronome" }
  | { type: "drums" }
  | { type: "subdivision"; value: Subdivision }
  | { type: "metronomeSound" }
  | { type: "soundPreset"; preset: Preset }
  | { type: "soundKit"; id: number }
  | { type: "newKit" }
  | { type: "editKit"; id: number }
  | { type: "kitFill"; preset: Preset }
  | { type: "clearSample"; instrument: Instrument; layer: Layer }
  | { type: "saveKit"; name: string }
  | { type: "cancelKit" }
  | { type: "deleteKit"; id: number }
  | { type: "bars"; count: number }
  | { type: "view"; view: View }
  | { type: "theme"; theme: Theme }
  | { type: "screenOff"; on: boolean }
  | { type: "language"; language: Language }
  | { type: "rotationLock"; rotation: Rotation | null }
  | { type: "saveGroove"; name: string }
  | { type: "openGroove"; id: number }
  | { type: "deleteGroove"; id: number }
  | { type: "barSkip"; play: number; skip: number }
  | { type: "barSkipOff" }
  | { type: "crash"; rule: Crash }
  | { type: "pulse"; value: Pulse }
  | { type: "random"; part: RandomPart; step: RandomStep }
  | { type: "density"; percent: number }
  | { type: "hiHatAccents"; accents: HiHatAccents }
  | { type: "feel"; feel: Feel }
  | { type: "accents"; count: number }
  | { type: "generateAccents" }
  | { type: "ghosts"; count: number }
  | { type: "generateGhosts" }
  | { type: "ghostRandomCount"; count: number }
  | { type: "kickRandomCount"; count: number }
  | { type: "baseKicks"; count: number }
  | { type: "generateBaseKicks" }
  | { type: "extraKicks"; count: number }
  | { type: "generateExtraKicks" }
  | { type: "fader"; fader: Fader; position: number }
  | { type: "solo"; instrument: Instrument }
  | { type: "mute"; instrument: Instrument };

export interface Hit {
  tick: number;
  instrument: Instrument;
  kind: Kind;
}

/** A note or a rest, spelled in Rust (crates/dpg-session/src/notation.rs). */
export interface NoteEvent {
  tick: number;
  ticks: number;
  /** 4 a quarter, 8 an 8th, 16 a 16th... */
  value: number;
  dots: number;
  rest: boolean;
  /** The note-value row: "16", "8.", "8t" - notes only. */
  label: string | null;
  hits: { instrument: Instrument; kind: Kind }[];
  /** "т" or "к" - notes only. */
  konnakol: string | null;
}

/** A beat, or two under a quarter-triplet bracket, beamed together. */
export interface NoteGroup {
  tick: number;
  ticks: number;
  tuplet: { notes: number; occupied: number } | null;
  events: NoteEvent[];
}

export interface Notation {
  count: { tick: number; label: string }[];
  bars: NoteGroup[][];
}

/** Each drum's light, 0 (dark) to 1, from what was just heard. */
export type Lit = Record<DrumInstrument | "crash", number>;

/** Where the sound is: the tick in the pattern, and the kit's lights. */
export interface Playhead {
  tick: number;
  lit: Lit;
  /** Tap tempo's blink, 0 to 1: bright on beats, dim on subdivisions. */
  blink: number;
}

export interface ChannelState {
  level: number;
  solo: boolean;
  mute: boolean;
}

/** The output, always reported. */
export interface OutputState {
  error: string | null;
  device: string;
  rate: number;
  latencyMs: number;
  xruns: number;
}

/** One instrument's files in the kit editor, by the names they were picked under. */
export interface SamplesState {
  normal: string | null;
  ghost: string | null;
}

/** The kit editor, while open; its kit is the one playing. */
export interface EditorState {
  /** The saved kit being changed; null for a new kit. */
  editing: number | null;
  name: string;
  /** The preset playing where there's no file. */
  fill: Preset;
  hiHat: SamplesState;
  snare: SamplesState;
  kick: SamplesState;
  crash: SamplesState;
}

/** Why the last kit command failed; `detail` is the system's own message. */
export type KitError =
  | { kind: "load"; instrument: Instrument; detail: string }
  | { kind: "needsNormal" }
  | { kind: "noName" }
  | { kind: "storage"; detail: string };

/** Why the last Grooves menu command failed; `detail` is the system's own message. */
export type GroovesError = { kind: "noName" } | { kind: "storage"; detail: string };

/** The session, reported once an output has opened. */
export interface SessionState {
  playing: boolean;
  bpm: number;
  metronome: boolean;
  subdivision: Subdivision;
  metronomeSound: ClickSound;
  /** The kit chosen in the Sound menu: a preset, or a saved kit's id. */
  kit: { preset: Preset } | { saved: number };
  /** The user's saved kits, listed after the presets. */
  kits: { id: number; name: string }[];
  editor: EditorState | null;
  kitError: KitError | null;
  /** The user's saved grooves, oldest first. */
  grooves: { id: number; name: string }[];
  groovesError: GroovesError | null;
  bars: number;
  view: View;
  /** Settings' theme. */
  theme: Theme;
  /** Settings' Play with the screen off. */
  screenOff: boolean;
  /** Settings' language. */
  language: Language;
  /** Where the screen is held; `null` while it turns with the phone. */
  rotationLock: Rotation | null;
  barSkip: { play: number; skip: number } | null;
  crash: Crash;
  hiHat: {
    pulse: Pulse;
    random: RandomView;
    density: number;
    accents: HiHatAccents;
  };
  snare: {
    feel: Feel;
    accents: number;
    ghosts: number;
    ghostLevel: number;
    accentRandom: RandomView;
    /** Ghost notes Random spreads over the whole pattern. */
    ghostRandomCount: number;
    ghostRandom: RandomView;
  };
  kick: {
    base: number;
    extra: number;
    extraLevel: number;
    /** Kicks Random adds to each bar's 1 over the whole pattern. */
    randomCount: number;
    random: RandomView;
  };
  mixer: {
    drums: number;
    /** The Drums toggle by Start. */
    drumsOn: boolean;
    metronome: number;
    hiHat: ChannelState;
    snare: ChannelState;
    kick: ChannelState;
  };
  ticksPerBeat: number;
  ticksPerBar: number;
  /** The pattern's hits, in tick order. */
  hits: Hit[];
  notation: Notation;
  limits: { count: number; ghostLevels: number; extraKickLevels: number };
}

/** The parts with a Random, and its buttons. */
export type RandomPart = "hiHat" | "accents" | "ghosts" | "kicks";
export type RandomStep = "fresh" | "back" | "forward";

/** A part's Random: on rather than the part's other rule, the variants
 *  heard (the most it remembers) and the one playing, from 0. */
export interface RandomView {
  on: boolean;
  heard: number;
  index: number;
}

export type Snapshot = OutputState & Partial<SessionState>;

/** The instruments with their own buttons, top to bottom. */
export type DrumInstrument = "hiHat" | "snare" | "kick";
