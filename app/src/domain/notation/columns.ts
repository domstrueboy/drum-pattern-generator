// The notation's columns, shared by the notation and Edit's grid.
import type { SessionState } from "../session";

/** What Edit asks of the columns: whether it's on, and whether 16ths were asked for. */
export interface EditGrid {
  on: boolean;
  fine: boolean;
}

/**
 * The notation's columns: steps of the groove's finest note - 8ths, or
 * 16ths once it has one or Edit asks for them (8th and 16th triplets on
 * the triplet grid). `between`: the notes between the 8ths, which have
 * no column without 16ths - so 16ths stay while there are any.
 */
export function noteColumns(
  s: Pick<SessionState, "notation" | "noteStep">,
  edit: EditGrid,
): { step: number; between: number } {
  const between = s.notation.bars
    .flat()
    .flatMap((g) => g.events)
    .filter((e) => !e.rest && e.tick % (2 * s.noteStep) !== 0)
    .reduce((notes, e) => notes + e.hits.length, 0);
  const finer = between > 0 || (edit.on && edit.fine);
  return { step: (finer ? 1 : 2) * s.noteStep, between };
}
