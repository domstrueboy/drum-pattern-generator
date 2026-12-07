// Every instrument a kit holds, the crash included: their order on the
// screen, their names and colours, and the kit presets.
import type { Labels } from "./labels";
import type { DrumInstrument, Instrument, Preset } from "./session";

/** The kit's instruments, as its rows list them. */
export const INSTRUMENTS: Instrument[] = ["hiHat", "snare", "kick", "crash"];

/** The drums with a fader, solo and mute of their own. */
export const DRUMS: DrumInstrument[] = ["hiHat", "snare", "kick"];

/** The kit presets, as the Sound menu lists them. */
export const PRESETS: Preset[] = ["rock", "hipHop", "electro", "jazz", "metal"];

/** The instrument's name on the screen. */
export function label(t: Labels, instrument: Instrument): string {
  return instrument === "crash" ? t.crash : t.instruments[instrument];
}

/** The instrument's colour, one of styles/tokens.css's. */
export function color(instrument: Instrument): string {
  return instrument === "hiHat" ? "var(--hi-hat)" : `var(--${instrument})`;
}
