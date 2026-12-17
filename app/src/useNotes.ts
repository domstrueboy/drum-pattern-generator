import { ref } from "vue";

// The Notes grid and the notation share where the grid is: a tap on the
// notation opens the grid there, and the notation marks what it shows.
const open = ref(false);
const focus = ref(0);
const shown = ref<{ from: number; to: number } | null>(null);

/** Whether the Notes grid is open, a tick it shows the part of, and the
 * ticks it shows now (`null` while it's closed). */
export function useNotes() {
  return { open, focus, shown };
}
