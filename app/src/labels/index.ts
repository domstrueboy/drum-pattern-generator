// Every label on the screen, in each language: the one Settings chose,
// or the phone's. Reading a label during render follows a change of
// language at once. Each language's words are in its own file.

import { shallowRef } from "vue";
import type {
  ClickSound,
  DrumInstrument,
  Feel,
  Corners,
  HiHatAccents,
  Kind,
  Language,
  Preset,
  Subdivision,
  Syllable,
  Theme,
} from "../domain/session";
import type { Mark } from "../domain/pulse";
import { en } from "./en";
import { ru } from "./ru";

export interface Labels {
  bars: string;
  /** Bar skip on its button, short to fit the Bars row. */
  barSkipButton: string;
  /** What Bar skip's drawings mean. */
  barSkipHint: string;
  /** In one line: which bar is on screen. */
  barOf: (bar: number, of: number) => string;
  stacked: string;
  scrolled: string;
  barSkip: string;
  metronome: string;
  bpm: string;
  less: string;
  more: string;
  muchLess: string;
  muchMore: string;
  clickSounds: Record<ClickSound, string>;
  subdivisions: Record<Subdivision, string>;
  theme: string;
  sound: string;
  grooves: string;
  settings: string;
  tapTempo: string;
  start: string;
  stop: string;
  drums: string;
  instruments: Record<DrumInstrument, string>;
  solo: string;
  mute: string;
  notation: string;
  /** The kit: Sound's presets, and the kit drawing for a screen reader. */
  kit: string;
  /** The count's 8th between beats: 1 & 2 &. */
  and: string;
  /** Konnakol's syllables, as written under the notes. */
  syllables: Record<Syllable, string>;
  /** The triplet mark in the note-value row: 8t. */
  triplet: string;
  /** The tabs: the Pattern screen's, beside Sound, Grooves and Settings. */
  pattern: string;
  /** The tab bar, for a screen reader. */
  screens: string;
  /** The part buttons' row, for a screen reader. */
  parts: string;
  /** Closes a sheet. */
  close: string;
  /** A part button, for a screen reader: its name and level. */
  levelOf: (part: string, percent: number) => string;
  presets: Record<Preset, string>;
  myKits: string;
  /** Saves the kit playing as a new kit of the user's own. */
  copy: string;
  rename: string;
  /** Takes every edited preset back to its factory sounds. */
  restorePresets: string;
  /** Restore's second press, to be sure. */
  restoreSure: string;
  delete: string;
  /** Delete's second press, to be sure. */
  deleteSure: string;
  name: string;
  /** The frame round the kit playing's name, Copy, Delete and fill. */
  thisKit: string;
  /** Where a drum's file is loaded now that Sound has no list of them. */
  filesHint: string;
  normalSample: string;
  ghostSample: string;
  /** A drum row's load button: its normal file, into the kit playing. */
  loadFile: string;
  removeFile: string;
  /** The preset playing where the kit has no file. */
  fill: string;
  save: string;
  kitErrors: {
    load: (instrument: string, detail: string) => string;
    needsNormal: string;
    noName: string;
    storage: (detail: string) => string;
  };
  /** The saved groove open, and what's said when it changed since. */
  openNow: string;
  changedSinceSaved: string;
  saveOver: string;
  saveAsNew: string;
  myGrooves: string;
  /** Opens a groove: a verb, apart from `openMark` (Открыть, Открыт). */
  open: string;
  /** Marks the open groove in the list. */
  openMark: string;
  groovesErrors: { noName: string; storage: (detail: string) => string };
  corners: string;
  cornerNames: Record<Corners, string>;
  screenOff: string;
  /** What Play with the screen off does, on and off. */
  screenOffHint: { on: string; off: string };
  on: string;
  language: string;
  /** Each language in itself, so it's found whatever the screen reads. */
  languages: Record<Language, string>;
  holdRotation: string;
  freeRotation: string;
  fewer: string;
  plenty: string;
  themeRows: { dark: string; light: string };
  themes: Record<Theme, string>;
  crash: string;
  crashNever: string;
  crashOnce: string;
  /** The crash sheet: "Plays" over Never and Once, "Every" before the periods. */
  crashPlays: string;
  crashEveryCaption: string;
  /** A period in that row: "8 bars". */
  crashPeriod: (bars: number) => string;
  off: string;
  pulse: string;
  /** The pulse row's marks, for a screen reader: triplet, dotted. */
  pulseMarks: Record<Mark, string>;
  swingReset: string;
  swingIdle: string;
  /** The swing slider's button at the triplet (67%). */
  swing: string;
  shuffle: string;
  /** The notation's mark over a swung groove, before its values: Swing 8: 67%. */
  swingMark: string;
  random: string;
  previousVariant: string;
  nextVariant: string;
  /** The Random frames' captions: over the whole pattern, or each bar its own. */
  wholePattern: string;
  eachBar: string;
  /** Under the kicks' Random while it plays. */
  kickRandomNote: string;
  density: string;
  feel: string;
  feels: Record<Feel, string>;
  accents: string;
  /** The snare's accents: hits added on top of the time feel's. */
  extraAccents: string;
  hiHatAccents: Record<HiHatAccents, string>;
  none: string;
  ghosts: string;
  generate: string;
  difficulty: string;
  baseKicks: string;
  extraKicks: string;
  /** Edit: the squares over the notation, to tap notes in and away. */
  edit: string;
  /** Edit's grid button: it says 8 or 16, a press the other. */
  gridNotes: string;
  /** Asked when 16ths can't go: notes sit between the 8ths. */
  clearBetween: (notes: number) => string;
  clear: string;
  cancel: string;
  /** A grid cell's kind, for a screen reader. */
  kinds: Record<Kind, string>;
}

const phone: Labels = navigator.language.toLowerCase().startsWith("ru") ? ru : en;
const chosen = shallowRef<Labels>(phone);

/** Each label read from the language chosen now. */
const labels = new Proxy({} as Labels, {
  get: (_, key) => chosen.value[key as keyof Labels],
});

/** Switches every label to Settings' language. */
export function setLanguage(language: Language) {
  chosen.value = language === "english" ? en : language === "russian" ? ru : phone;
  document.documentElement.lang = chosen.value === ru ? "ru" : "en";
}

/** The labels in the screen's language. */
export function useLabels(): Labels {
  return labels;
}

/** A count a bar as a menu shows it: `3`, or `2–3` where the bars differ. */
export function countLabel(low: number, high: number): string {
  return low < high ? `${low}–${high}` : `${high}`;
}
