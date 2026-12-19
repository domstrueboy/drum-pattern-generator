import { describe, expect, it } from "vitest";
import { SLOP_PX, TRAVEL_PX, gesture, levelAt, useLevelDrag } from "./useLevelDrag";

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

describe("useLevelDrag", () => {
  const at = (x: number, y: number) =>
    ({ button: 0, clientX: x, clientY: y, pointerId: 1, currentTarget: {} }) as unknown as PointerEvent;

  function drag() {
    const done = { taps: 0, levels: [] as number[] };
    const { listeners } = useLevelDrag({
      level: () => 0.5,
      tap: () => done.taps++,
      slide: (level) => done.levels.push(level),
    });
    return { done, on: listeners };
  }

  it("opens once on a tap, whatever the click says of itself", () => {
    const { done, on } = drag();
    on.onPointerdown(at(10, 100));
    on.onPointerup();
    on.onClick();
    expect(done.taps).toBe(1);
  });

  it("opens on a key's click, with no finger before it", () => {
    const { done, on } = drag();
    on.onClick();
    expect(done.taps).toBe(1);
  });

  it("sets the level on a slide, and the click after it doesn't open", () => {
    const { done, on } = drag();
    on.onPointerdown(at(10, 100));
    on.onPointermove(at(10, 100 - TRAVEL_PX / 5));
    on.onPointerup();
    on.onClick();
    expect(done.taps).toBe(0);
    expect(done.levels[done.levels.length - 1]).toBeCloseTo(0.7);
  });

  it("taps again after a slide that had no click", () => {
    const { done, on } = drag();
    on.onPointerdown(at(10, 100));
    on.onPointermove(at(10, 60));
    on.onPointerup();
    on.onPointerdown(at(10, 100));
    on.onPointerup();
    on.onClick();
    expect(done.taps).toBe(1);
  });
});
