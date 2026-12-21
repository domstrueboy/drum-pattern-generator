import { describe, expect, it } from "vitest";
import type { Notation, NoteEvent } from "../session";
import { noteColumns } from "./columns";

// 8ths are 2 steps of `noteStep` ticks apart; a 16th is one.
const NOTE_STEP = 6;

function note(tick: number, rest = false): NoteEvent {
  const hits: NoteEvent["hits"] = rest ? [] : [{ instrument: "kick", kind: "normal" }];
  return { tick, ticks: NOTE_STEP, value: 16, dots: 0, rest, label: null, hits, konnakol: null };
}

function grooveWith(...events: NoteEvent[]) {
  const notation: Notation = { count: [], bars: [[{ tick: 0, ticks: 48, tuplet: null, events }]] };
  return { notation, noteStep: NOTE_STEP };
}

const off = { on: false, fine: false };

describe("noteColumns", () => {
  it("gives 8th columns to a groove of 8ths", () => {
    expect(noteColumns(grooveWith(note(0), note(12)), off)).toEqual({ step: 12, between: 0 });
  });

  it("gives 16th columns, and keeps them, once a note is off the 8ths", () => {
    const groove = grooveWith(note(0), note(6));
    expect(noteColumns(groove, off)).toEqual({ step: 6, between: 1 });
    expect(noteColumns(groove, { on: true, fine: false })).toEqual({ step: 6, between: 1 });
  });

  it("gives 16ths to an 8ths groove only while Edit asks for them", () => {
    const groove = grooveWith(note(0), note(12));
    expect(noteColumns(groove, { on: true, fine: true }).step).toBe(6);
    expect(noteColumns(groove, { on: false, fine: true }).step).toBe(12);
  });

  it("counts each drum of a note between the 8ths", () => {
    const both: NoteEvent = {
      ...note(6),
      hits: [
        { instrument: "hiHat", kind: "normal" },
        { instrument: "kick", kind: "normal" },
      ],
    };
    expect(noteColumns(grooveWith(note(0), both, note(18)), off).between).toBe(3);
  });

  it("doesn't count a rest off the 8ths as a note", () => {
    expect(noteColumns(grooveWith(note(0), note(6, true)), off).between).toBe(0);
  });
});
