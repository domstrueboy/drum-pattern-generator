// A sheet pulled down: it follows the finger, and far enough it closes;
// short of that it settles back. Which a move is gets decided past a few
// pixels: mostly down is a pull, anything else is the page's. Never from
// a control with a drag of its own (a slider, a part button's level), nor
// while the sheet is scrolled down. A mouse pulls by the handle only.

import { type Ref, ref } from "vue";

/** How far, in CSS px, a sheet is pulled down to close. */
export const CLOSE_PX = 80;
/** How far a finger moves, in CSS px, before it's a pull or not. */
export const DECIDE_PX = 8;

/** What a finger's move so far makes of it. */
export function pullGesture(dx: number, dy: number): "undecided" | "pull" | "not" {
  if (Math.max(Math.abs(dx), Math.abs(dy)) < DECIDE_PX) return "undecided";
  return dy > Math.abs(dx) ? "pull" : "not";
}

/**
 * Whether a press on `target` may pull the sheet: not on a field or a
 * control with a drag of its own (`data-drag`), nor in `body` while it's
 * scrolled down - a pull there scrolls it back first.
 */
export function mayPull(target: EventTarget | null, body: HTMLElement | null): boolean {
  const el =
    target && typeof (target as Element).closest === "function" ? (target as Element) : null;
  if (el?.closest("input, textarea, [data-drag]")) return false;
  return !(el && body?.contains(el) && body.scrollTop > 0);
}

interface Options {
  /** The sheet's scrolling part. */
  body: Ref<HTMLElement | null>;
  close: () => void;
}

/**
 * How far the sheet is pulled now and whether a finger is on it, and the
 * listeners, for `v-bind`: the sheet's (touch) and its handle's (mouse).
 */
export function useSheetPull({ body, close }: Options) {
  const pulled = ref(0);
  const pulling = ref(false);
  let from: { x: number; y: number } | null = null;

  function start(x: number, y: number, target: EventTarget | null) {
    from = mayPull(target, body.value) ? { x, y } : null;
    pulling.value = false;
  }

  /** Whether the move is the sheet's: once a pull, it stops the scroll. */
  function move(x: number, y: number): boolean {
    if (!from) return false;
    const [dx, dy] = [x - from.x, y - from.y];
    if (!pulling.value) {
      const gesture = pullGesture(dx, dy);
      if (gesture === "undecided") return false;
      if (gesture === "not") {
        from = null;
        return false;
      }
      pulling.value = true;
    }
    pulled.value = Math.max(0, dy);
    return true;
  }

  function end() {
    if (pulling.value && pulled.value > CLOSE_PX) close();
    else pulled.value = 0;
    pulling.value = false;
    from = null;
  }

  const sheetListeners = {
    onTouchstart(event: TouchEvent) {
      const touch = event.touches[0];
      if (event.touches.length === 1) start(touch.clientX, touch.clientY, event.target);
      else from = null;
    },
    onTouchmove(event: TouchEvent) {
      const touch = event.touches[0];
      if (move(touch.clientX, touch.clientY) && event.cancelable) event.preventDefault();
    },
    onTouchend: end,
    onTouchcancel: end,
  };

  // Elsewhere a mouse clicks and selects.
  const handleListeners = {
    onPointerdown(event: PointerEvent) {
      if (event.pointerType !== "mouse") return;
      start(event.clientX, event.clientY, event.target);
      (event.currentTarget as Element).setPointerCapture?.(event.pointerId);
    },
    onPointermove(event: PointerEvent) {
      if (event.pointerType === "mouse") move(event.clientX, event.clientY);
    },
    onPointerup(event: PointerEvent) {
      if (event.pointerType === "mouse") end();
    },
  };

  return { pulled, pulling, sheetListeners, handleListeners };
}
