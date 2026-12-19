// A button that repeats while held, as a stock metronome's - and +: one
// step on the press, then a steady run after a pause until released.
// Input, not timing: each step is a command, and what sounds when stays
// Rust's.
//
// A finger that lands on the button may be starting a scroll, so on touch
// the press counts only once it's known: lifted where it landed (one
// step), or held still past the pause (the run). A mouse steps at once.

import { onBeforeUnmount } from "vue";

const DELAY_MS = 400;
const REPEAT_MS = 80;
/** How far a finger may wander, in CSS px, and still be pressing. */
const SLOP_PX = 10;

/**
 * A function that gives a button's listeners, for `v-bind`: they run
 * `step` on a press and again while it's held. One hold at a time per
 * component.
 */
export function useHold() {
  let delay: number | undefined;
  let repeat: number | undefined;
  /** A touch press not stepped yet: the step waits for the finger. */
  let pending = false;
  let from: { x: number; y: number } | null = null;

  function stop() {
    window.clearTimeout(delay);
    window.clearInterval(repeat);
    delay = repeat = undefined;
    pending = false;
    from = null;
  }

  onBeforeUnmount(stop);

  return (step: () => void) => ({
    onPointerdown(event: PointerEvent) {
      if (event.button !== 0) return;
      stop();
      if (event.pointerType === "mouse") {
        step();
      } else {
        pending = true;
        from = { x: event.clientX, y: event.clientY };
      }
      delay = window.setTimeout(() => {
        if (pending) step();
        pending = false;
        repeat = window.setInterval(step, REPEAT_MS);
      }, DELAY_MS);
    },
    // A finger that moves is scrolling, not pressing.
    onPointermove(event: PointerEvent) {
      if (from && Math.hypot(event.clientX - from.x, event.clientY - from.y) > SLOP_PX) stop();
    },
    onPointerup() {
      if (pending) step();
      stop();
    },
    onPointerleave: stop,
    // The web view took the finger for a scroll.
    onPointercancel: stop,
    // A key press; a pointer's press has stepped already.
    onClick(event: MouseEvent) {
      if (event.detail === 0) step();
    },
    // A long press would open the web view's menu.
    onContextmenu(event: Event) {
      event.preventDefault();
    },
  });
}
