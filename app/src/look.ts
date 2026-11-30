// The screen's themes, as the Color menu offers them: four dark, four
// light. Each is a soft pairing of two close colours; a light one turns
// the screen to dark ink.

/** A theme's name, as the session holds it. */
export type Theme = "black" | "navy" | "plum" | "green" | "white" | "cream" | "rose" | "sky";

export interface Look {
  /** The main colour. */
  from: string;
  /** Its partner, a shade along. */
  to: string;
  /** Light: the screen reads best in dark ink. */
  light: boolean;
}

/** Every theme's colours. */
export const LOOKS: Record<Theme, Look> = {
  black: { from: "rgb(4, 5, 11)", to: "rgb(4, 5, 11)", light: false },
  navy: { from: "rgb(13, 22, 44)", to: "rgb(24, 34, 64)", light: false },
  plum: { from: "rgb(34, 20, 42)", to: "rgb(52, 31, 62)", light: false },
  green: { from: "rgb(12, 31, 28)", to: "rgb(20, 46, 41)", light: false },
  white: { from: "rgb(250, 250, 247)", to: "rgb(240, 240, 235)", light: true },
  cream: { from: "rgb(250, 243, 226)", to: "rgb(244, 232, 206)", light: true },
  rose: { from: "rgb(249, 228, 234)", to: "rgb(241, 214, 224)", light: true },
  sky: { from: "rgb(224, 236, 248)", to: "rgb(208, 224, 242)", light: true },
};

/** The Color menu's two rows. */
export const DARK: Theme[] = ["black", "navy", "plum", "green"];
export const LIGHT: Theme[] = ["white", "cream", "rose", "sky"];
