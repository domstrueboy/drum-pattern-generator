import { describe, expect, it } from "vitest";
import { allows, split, withMark, withNote } from "./pulse";
import type { Pulse } from "./session";

const ALL: Pulse[] = ["4", "8", "16", "4t", "8t", "16t", "4.", "8."];

describe("pulse", () => {
  it("splits every pulse into its note and mark, and back", () => {
    for (const pulse of ALL) {
      const { note, mark } = split(pulse);
      expect(`${note}${mark ?? ""}`).toBe(pulse);
    }
    expect(split("16t")).toEqual({ note: "16", mark: "t" });
    expect(split("8")).toEqual({ note: "8", mark: null });
  });

  it("has no dotted 16th", () => {
    expect(allows("16", ".")).toBe(false);
    expect(allows("16", "t")).toBe(true);
    expect(allows("4", ".")).toBe(true);
  });

  it("keeps the mark when the note changes, where the note takes it", () => {
    expect(withNote("8t", "4")).toBe("4t");
    expect(withNote("8.", "4")).toBe("4.");
    expect(withNote("8.", "16")).toBe("16");
    expect(withNote("16", "8")).toBe("8");
  });

  it("turns a mark on, swaps it for the other, and off again", () => {
    expect(withMark("8", "t")).toBe("8t");
    expect(withMark("8t", ".")).toBe("8.");
    expect(withMark("8.", ".")).toBe("8");
    expect(withMark("16", ".")).toBe("16");
  });
});
