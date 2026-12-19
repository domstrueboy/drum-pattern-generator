// The parts the screen shows a button for: the kit's four instruments and
// the metronome. Their order, names and colours, which have a level,
// solo and mute, and which files a drum takes; and the kit presets.
import type { Labels } from "../labels";
import type {
  DrumInstrument,
  Fader,
  Instrument,
  Layer,
  Preset,
  SessionState,
} from "./session";

/** A part with a button of its own: an instrument of the kit, or the metronome. */
export type Part = Instrument | "metronome";

/** Every part, in the order of their buttons. */
export const PARTS: Part[] = ["hiHat", "snare", "kick", "crash", "metronome"];

/** The kit's instruments, as its rows list them. */
export const INSTRUMENTS: Instrument[] = ["hiHat", "snare", "kick", "crash"];

/** The drums with a level, solo and mute of their own. */
export const DRUMS: DrumInstrument[] = ["hiHat", "snare", "kick"];

/** The kit presets, as the Sound menu lists them. */
export const PRESETS: Preset[] = ["rock", "hipHop", "electro", "jazz", "metal"];

/** The fader that sets a part's level; the crash has none. */
export function fader(part: Part): Fader | null {
  return part === "crash" ? null : part;
}

/** Whether a part has solo and mute: the drums with a level do. */
export function soloMute(part: Part): part is DrumInstrument {
  return (DRUMS as Part[]).includes(part);
}

/** The files an instrument takes: a ghost only where the groove plays ghost notes. */
export function layers(instrument: Instrument): Layer[] {
  return instrument === "snare" ? ["normal", "ghost"] : ["normal"];
}

/** The part's name on the screen. */
export function label(t: Labels, part: Part): string {
  if (part === "crash") return t.crash;
  if (part === "metronome") return t.metronome;
  return t.instruments[part];
}

/**
 * The instrument's name, marked ` *` while it has notes set by hand
 * outside its counts, as an edited preset is.
 */
export function markedLabel(t: Labels, s: SessionState, instrument: Instrument): string {
  const edited = instrument !== "crash" && s[instrument].edited;
  return edited ? `${label(t, instrument)} *` : label(t, instrument);
}

/** The part's colour, one of styles/tokens.css's: the metronome's is amber. */
export function color(part: Part): string {
  if (part === "metronome") return "var(--on)";
  return part === "hiHat" ? "var(--hi-hat)" : `var(--${part})`;
}
