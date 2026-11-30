// The background the Color menu's fader picks: white, through pastels and
// deeper tones, to black. Each position is a soft pairing of two
// neighbouring colours. A light background turns the screen to dark ink.

type Rgb = [number, number, number];

/** The fader's path, left to right; the last is the screen's first look. */
const STOPS: Rgb[] = [
  [250, 250, 247], // white
  [250, 241, 222], // cream
  [251, 222, 205], // peach
  [246, 210, 222], // rose
  [224, 213, 241], // lavender
  [205, 224, 243], // sky
  [206, 236, 223], // mint
  [70, 108, 112], // teal
  [62, 44, 74], // plum
  [24, 32, 58], // navy
  [18, 20, 27], // charcoal
  [4, 5, 11], // black
];

/** How far apart the pairing's two colours sit on the path. */
const PAIR = 0.06;

function at(position: number): Rgb {
  const p = Math.min(Math.max(position, 0), 1) * (STOPS.length - 1);
  const i = Math.min(Math.floor(p), STOPS.length - 2);
  const f = p - i;
  return STOPS[i].map((c, k) => Math.round(c + (STOPS[i + 1][k] - c) * f)) as Rgb;
}

const css = ([r, g, b]: Rgb) => `rgb(${r}, ${g}, ${b})`;

/** Relative luminance, 0 (black) to 1 (white). */
function luminance(rgb: Rgb): number {
  const [r, g, b] = rgb.map((c) => {
    const s = c / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export interface Background {
  /** The main colour. */
  from: string;
  /** Its partner, a little further along the path. */
  to: string;
  /** Light enough that the screen reads best in dark ink. */
  light: boolean;
}

/** The background at the fader's `position`, 0 (white) to 1 (black). */
export function background(position: number): Background {
  const from = at(position);
  const to = at(position + PAIR);
  return { from: css(from), to: css(to), light: luminance(from) > 0.3 };
}

/** The fader's track: the whole path as a CSS gradient. */
export const TRACK = `linear-gradient(to right, ${STOPS.map(css).join(", ")})`;
