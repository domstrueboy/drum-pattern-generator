import { watchEffect } from "vue";
import { LOOKS } from "../domain/look";
import type { Theme } from "../domain/session";

/**
 * Settings' theme on the page: its two colours, and which kind of theme
 * it is, so tokens.css gives dark ink on a light one. Used once, by the app.
 */
export function useTheme(theme: () => Theme | undefined) {
  watchEffect(() => {
    const look = LOOKS[theme() ?? "black"];
    const root = document.documentElement;
    root.style.setProperty("--bg", look.from);
    root.style.setProperty("--bg-to", look.to);
    root.dataset.theme = look.light ? "light" : "dark";
  });
}
