import { ref } from "vue";
import type { SessionState } from "./session";

// Notes' row and the notation share whether the grid is on and whether
// 16ths were asked for.
const open = ref(false);
const fine = ref(false);

/** Whether Notes is on, and whether 16ths were asked for. */
export function useNotes() {
  return { open, fine };
}

/**
 * The notation's columns: steps of the groove's finest note - 8ths, or
 * 16ths once it has one or Notes asks for them (8th and 16th triplets on
 * the triplet grid). `needed`: a note off the 8ths has no column without
 * 16ths, so they can't be turned off then.
 */
export function noteColumns(s: SessionState): { step: number; needed: boolean } {
  const needed = s.notation.bars
    .flat()
    .flatMap((g) => g.events)
    .some((e) => !e.rest && e.tick % (2 * s.noteStep) !== 0);
  const finer = needed || (open.value && fine.value);
  return { step: (finer ? 1 : 2) * s.noteStep, needed };
}
