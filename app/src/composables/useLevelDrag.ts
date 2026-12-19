// A part button's two gestures: a tap opens its sheet, a slide up or
// down sets its level. Which one is decided as the finger moves: past a
// few pixels mostly upright it's a slide, any other move is neither, and
// a finger lifted where it landed is a tap. The tap is the button's own
// click, as for a key, so it comes once whatever the web view sends.

import { ref } from "vue";

/** How far a finger may move, in CSS px, and still be a tap. */
export const SLOP_PX = 8;
/** A finger's travel, in CSS px, from silent to full. */
export const TRAVEL_PX = 150;
/** A key press's step: arrow up or down. */
const KEY_STEP = 0.05;

/** What a finger's move so far makes of the press. */
export function gesture(dx: number, dy: number): "press" | "slide" | "neither" {
  if (Math.hypot(dx, dy) <= SLOP_PX) return "press";
  return Math.abs(dy) > Math.abs(dx) ? "slide" : "neither";
}

/** The level a slide reaches: `rise` px up from where it began at `from`. */
export function levelAt(from: number, rise: number): number {
  return Math.min(1, Math.max(0, from + rise / TRAVEL_PX));
}

interface Options {
  /** The level now, 0 to 1; `null` for a part without one - a tap only. */
  level: () => number | null;
  tap: () => void;
  slide: (level: number) => void;
}

/**
 * The listeners for the button, for `v-bind`, and the level while a
 * slide is on - shown before the session's snapshot catches up.
 */
export function useLevelDrag({ level, tap, slide }: Options) {
  const sliding = ref<number | null>(null);
  let start: { x: number; y: number; level: number } | null = null;
  let state: "press" | "slide" | "neither" = "press";
  /** A slide or a sideways move just ended: the click after it isn't a tap. */
  let moved = false;

  function end() {
    start = null;
    sliding.value = null;
  }

  const listeners = {
    onPointerdown(event: PointerEvent) {
      if (event.button !== 0) return;
      start = { x: event.clientX, y: event.clientY, level: level() ?? 0 };
      state = "press";
      moved = false;
      // Moves past the button's edge still count.
      (event.currentTarget as Element).setPointerCapture?.(event.pointerId);
    },
    onPointermove(event: PointerEvent) {
      if (!start) return;
      const dx = event.clientX - start.x;
      const rise = start.y - event.clientY;
      if (state === "press") state = gesture(dx, rise);
      if (state === "slide" && level() !== null) {
        sliding.value = levelAt(start.level, rise);
        slide(sliding.value);
      }
    },
    onPointerup() {
      if (start && state !== "press") moved = true;
      end();
    },
    onPointercancel: end,
    onClick() {
      if (moved) moved = false;
      else tap();
    },
    onKeydown(event: KeyboardEvent) {
      const now = level();
      if (now === null) return;
      const step = event.key === "ArrowUp" ? KEY_STEP : event.key === "ArrowDown" ? -KEY_STEP : 0;
      if (!step) return;
      event.preventDefault();
      slide(Math.min(1, Math.max(0, now + step)));
    },
    // A long press would open the web view's menu.
    onContextmenu(event: Event) {
      event.preventDefault();
    },
  };

  return { listeners, sliding };
}
