import { ref, shallowRef } from "vue";
import type { BarLayout } from "./notation/drawBar";

// The Notes grid and the notation share where the grid is and where the
// notation drew each beat: the grid's columns sit under their notes, the
// notation marks what the grid shows, and a tap on it moves the grid there.
const open = ref(false);
const focus = ref(0);
const fine = ref(false);
const shown = ref<{ from: number; to: number; step: number } | null>(null);
const drawn = shallowRef<{ layouts: BarLayout[]; width: number }>({ layouts: [], width: 0 });

/**
 * Whether the Notes grid is open; a tick it shows the part of; whether
 * 16ths were asked for; the ticks it shows now and its step (`null` while
 * it's closed); and each bar as the notation drew it, at its width.
 */
export function useNotes() {
  return { open, focus, fine, shown, drawn };
}

/**
 * Where a column starting at `tick` begins in a drawn bar: halfway between
 * the step before and its own, so no note is cut in two - the bar's own
 * edges at its ends.
 */
export function edge(
  layout: BarLayout,
  tick: number,
  step: number,
  bar: { from: number; to: number; width: number },
): number {
  if (tick <= bar.from) return 0;
  if (tick >= bar.to) return bar.width;
  return layout.xAt(tick - step / 2);
}
