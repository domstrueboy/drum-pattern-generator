import { describe, expect, it } from "vitest";
import { ref } from "vue";
import { CLOSE_PX, DECIDE_PX, mayPull, pullGesture, useSheetPull } from "./useSheetPull";

/** A stand-in for an element: inside a control with a drag, or not. */
const element = (owned = false) => ({ closest: () => (owned ? {} : null) });
/** A stand-in for the sheet's body, scrolled down this far. */
const body = (scrollTop = 0) => ({ contains: () => true, scrollTop });

describe("pullGesture", () => {
  it("is undecided within a few pixels", () => {
    expect(pullGesture(DECIDE_PX - 1, DECIDE_PX - 1)).toBe("undecided");
  });

  it("is a pull once the finger moves mostly down", () => {
    expect(pullGesture(3, DECIDE_PX)).toBe("pull");
  });

  it("is not the sheet's once it moves sideways or up", () => {
    expect(pullGesture(20, 10)).toBe("not");
    expect(pullGesture(0, -20)).toBe("not");
  });
});

describe("mayPull", () => {
  const top = body() as unknown as HTMLElement;

  it("pulls from anywhere at the top of the sheet", () => {
    expect(mayPull(element() as unknown as Element, top)).toBe(true);
    expect(mayPull(null, top)).toBe(true);
  });

  it("leaves a control with a drag of its own its drag", () => {
    expect(mayPull(element(true) as unknown as Element, top)).toBe(false);
  });

  it("scrolls a sheet that's scrolled down back first", () => {
    const scrolled = body(40) as unknown as HTMLElement;
    expect(mayPull(element() as unknown as Element, scrolled)).toBe(false);
  });
});

describe("useSheetPull", () => {
  /** A one-finger touch at `y`, and whether its default was stopped. */
  function touch(y: number, x = 10, fingers = 1) {
    const event = {
      touches: Array.from({ length: fingers }, () => ({ clientX: x, clientY: y })),
      target: element(),
      cancelable: true,
      stopped: false,
      preventDefault() {
        this.stopped = true;
      },
    };
    return event as unknown as TouchEvent & { stopped: boolean };
  }

  function sheet() {
    const done = { closed: 0 };
    const pull = useSheetPull({
      body: ref(body() as unknown as HTMLElement),
      close: () => done.closed++,
    });
    return { done, ...pull, on: pull.sheetListeners };
  }

  it("follows the finger down and closes past the line", () => {
    const { done, pulled, pulling, on } = sheet();
    on.onTouchstart(touch(100));
    const move = touch(100 + CLOSE_PX + 10);
    on.onTouchmove(move);
    expect(pulling.value).toBe(true);
    expect(pulled.value).toBe(CLOSE_PX + 10);
    expect(move.stopped).toBe(true);
    on.onTouchend();
    expect(done.closed).toBe(1);
  });

  it("settles back when let go short of the line", () => {
    const { done, pulled, on } = sheet();
    on.onTouchstart(touch(100));
    on.onTouchmove(touch(100 + CLOSE_PX / 2));
    on.onTouchend();
    expect(done.closed).toBe(0);
    expect(pulled.value).toBe(0);
  });

  it("leaves a sideways move to the page, even if it turns down", () => {
    const { pulling, on } = sheet();
    on.onTouchstart(touch(100, 10));
    const sideways = touch(100, 40);
    on.onTouchmove(sideways);
    on.onTouchmove(touch(100 + CLOSE_PX * 2, 40));
    expect(pulling.value).toBe(false);
    expect(sideways.stopped).toBe(false);
  });

  it("isn't pulled by two fingers", () => {
    const { pulling, on } = sheet();
    on.onTouchstart(touch(100, 10, 2));
    on.onTouchmove(touch(100 + CLOSE_PX * 2));
    expect(pulling.value).toBe(false);
  });

  it("isn't pulled from a control with a drag of its own", () => {
    const { pulling, on } = sheet();
    on.onTouchstart({ ...touch(100), target: element(true) } as unknown as TouchEvent);
    on.onTouchmove(touch(100 + CLOSE_PX * 2));
    expect(pulling.value).toBe(false);
  });

  it("is pulled by a mouse on the handle, and by nothing else there", () => {
    const { done, handleListeners: on } = sheet();
    const at = (y: number, pointerType = "mouse") =>
      ({
        pointerType,
        clientX: 10,
        clientY: y,
        target: element(),
        currentTarget: {},
        pointerId: 1,
      }) as unknown as PointerEvent;
    on.onPointerdown(at(100, "touch"));
    on.onPointermove(at(100 + CLOSE_PX * 2, "touch"));
    on.onPointerup(at(100 + CLOSE_PX * 2, "touch"));
    expect(done.closed).toBe(0);
    on.onPointerdown(at(100));
    on.onPointermove(at(100 + CLOSE_PX * 2));
    on.onPointerup(at(100 + CLOSE_PX * 2));
    expect(done.closed).toBe(1);
  });
});
