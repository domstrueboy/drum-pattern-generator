// Names and colours for every instrument a kit holds, the crash included.
import type { Labels } from "../labels";
import type { Instrument } from "../session";

/** The instrument's name on the screen. */
export function instrumentLabel(t: Labels, instrument: Instrument): string {
  return instrument === "crash" ? t.crash : t.instruments[instrument];
}

/** The instrument's colour, as App.vue names it. */
export function instrumentColor(instrument: Instrument): string {
  return instrument === "hiHat" ? "var(--hi-hat)" : `var(--${instrument})`;
}
