import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useHold } from "./useHold";

// No component here: the hold's clean-up on unmount has nothing to attach to.
vi.spyOn(console, "warn").mockImplementation(() => {});

function press(pointerType: string, x = 0, y = 0) {
  return { button: 0, pointerType, clientX: x, clientY: y } as PointerEvent;
}

function move(x: number, y: number) {
  return { clientX: x, clientY: y } as PointerEvent;
}

describe("useHold", () => {
  let steps = 0;
  let on: ReturnType<ReturnType<typeof useHold>>;

  beforeEach(() => {
    vi.useFakeTimers();
    vi.stubGlobal("window", globalThis);
    steps = 0;
    on = useHold()(() => steps++);
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("steps at once for a mouse", () => {
    on.onPointerdown(press("mouse"));
    expect(steps).toBe(1);
    on.onPointerup();
    expect(steps).toBe(1);
  });

  it("steps for a tap once the finger lifts", () => {
    on.onPointerdown(press("touch"));
    expect(steps).toBe(0);
    on.onPointerup();
    expect(steps).toBe(1);
  });

  it("doesn't step for a scroll that starts on the button", () => {
    on.onPointerdown(press("touch", 100, 100));
    on.onPointermove(move(100, 130));
    on.onPointerup();
    expect(steps).toBe(0);
  });

  it("doesn't step when the web view takes the finger for a scroll", () => {
    on.onPointerdown(press("touch"));
    on.onPointercancel();
    vi.advanceTimersByTime(1000);
    expect(steps).toBe(0);
  });

  it("forgives a finger that wanders a little", () => {
    on.onPointerdown(press("touch", 100, 100));
    on.onPointermove(move(104, 103));
    on.onPointerup();
    expect(steps).toBe(1);
  });

  it("steps after the pause for a held finger, then keeps stepping", () => {
    on.onPointerdown(press("touch"));
    vi.advanceTimersByTime(399);
    expect(steps).toBe(0);
    vi.advanceTimersByTime(1);
    expect(steps).toBe(1);
    vi.advanceTimersByTime(160);
    expect(steps).toBe(3);
    on.onPointerup();
    vi.advanceTimersByTime(1000);
    expect(steps).toBe(3);
  });
});
