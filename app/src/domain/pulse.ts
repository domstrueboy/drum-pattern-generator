// The hi-hat's pulse in one row: a note (4, 8, 16) and a triplet or dotted
// mark on it. The two marks switch each other off, and a dotted 16th isn't
// a pulse, so 16 and the dot don't go together.
import type { Pulse } from "./session";

export type Note = "4" | "8" | "16";
export type Mark = "t" | ".";

export const NOTES: readonly Note[] = ["4", "8", "16"];
export const MARKS: readonly Mark[] = ["t", "."];

/** The note and the mark of a pulse; `null` for a straight one. */
export function split(pulse: Pulse): { note: Note; mark: Mark | null } {
  const mark = pulse.endsWith("t") ? "t" : pulse.endsWith(".") ? "." : null;
  const note = (mark ? pulse.slice(0, -1) : pulse) as Note;
  return { note, mark };
}

/** Whether the note takes the mark. */
export function allows(note: Note, mark: Mark): boolean {
  return !(note === "16" && mark === ".");
}

/** Another note, the mark kept where the note takes it. */
export function withNote(pulse: Pulse, note: Note): Pulse {
  const { mark } = split(pulse);
  return (mark && allows(note, mark) ? `${note}${mark}` : note) as Pulse;
}

/** A mark pressed: on, in place of the other, or off again if it was on. */
export function withMark(pulse: Pulse, mark: Mark): Pulse {
  const { note, mark: now } = split(pulse);
  if (now === mark) return note;
  return (allows(note, mark) ? `${note}${mark}` : pulse) as Pulse;
}
