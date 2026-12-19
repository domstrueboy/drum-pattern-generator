import { describe, expect, it } from "vitest";
import { SLOP_PX, TRAVEL_PX, gesture, levelAt } from "./useLevelDrag";

describe("gesture", () => {
  it("is still a press within a few pixels", () => {
    expect(gesture(SLOP_PX / 2, -SLOP_PX / 2)).toBe("press");
  });

  it("is a slide once the finger moves mostly up or down", () => {
    expect(gesture(3, 20)).toBe("slide");
    expect(gesture(-3, -20)).toBe("slide");
  });

  it("is neither once the finger moves mostly sideways", () => {
    expect(gesture(20, 5)).toBe("neither");
  });
});

describe("levelAt", () => {
  it("rises with the finger, a whole travel from silent to full", () => {
    expect(levelAt(0, TRAVEL_PX)).toBe(1);
    expect(levelAt(0.5, -TRAVEL_PX / 2)).toBe(0);
    expect(levelAt(0.2, TRAVEL_PX / 10)).toBeCloseTo(0.3);
  });

  it("stays between silent and full", () => {
    expect(levelAt(0.9, TRAVEL_PX)).toBe(1);
    expect(levelAt(0.1, -TRAVEL_PX)).toBe(0);
  });
});
