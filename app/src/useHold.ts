// A button that repeats while held, as a stock metronome's - and +: one
// step on the press, then a steady run after a pause until released.
// Input, not timing: each step is a command, and what sounds when stays
// Rust's.

import { onBeforeUnmount } from "vue";

const DELAY_MS = 400;
const REPEAT_MS = 80;

/**
 * A function that gives a button's listeners, for `v-bind`: they run
 * `step` on a press and again while it's held. One hold at a time per
 * component.
 */
export function useHold() {
  let delay: number | undefined;
  let repeat: number | undefined;

  function stop() {
    window.clearTimeout(delay);
    window.clearInterval(repeat);
    delay = repeat = undefined;
  }

  onBeforeUnmount(stop);

  return (step: () => void) => ({
    onPointerdown(event: PointerEvent) {
      if (event.button !== 0) return;
      stop();
      step();
      delay = window.setTimeout(() => {
        repeat = window.setInterval(step, REPEAT_MS);
      }, DELAY_MS);
    },
    onPointerup: stop,
    onPointerleave: stop,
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
