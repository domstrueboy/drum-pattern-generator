<script setup lang="ts">
// A sheet: risen from the bottom over the screen, as tall as what it holds
// and no taller than its place - past that, it scrolls. Pulled down
// anywhere it follows the finger, and far enough it closes, as ✕ and Back
// do; short of that it settles back. Not from a control with a drag of
// its own (a slider, a part button's level), nor while scrolled down.
import { ref } from "vue";

/** `pull`: a pull down closes it - off where it isn't risen from below. */
defineProps<{ color: string; label: string; pull?: boolean }>();
const emit = defineEmits<{ close: [] }>();

/** How far, in CSS px, it's pulled down to close. */
const CLOSE_PX = 80;
/** How far a finger moves before it's a pull or not. */
const DECIDE_PX = 8;

const body = ref<HTMLElement | null>(null);
/** How far it's pulled down now. */
const pulled = ref(0);
const pulling = ref(false);
let from: { x: number; y: number } | null = null;

function start(x: number, y: number, target: EventTarget | null) {
  const el = target instanceof Element ? target : null;
  const owned = el?.closest("input, textarea, [data-drag]");
  const scrolled = el && body.value?.contains(el) && body.value.scrollTop > 0;
  from = owned || scrolled ? null : { x, y };
  pulling.value = false;
}

/** Whether the move is the sheet's: once a pull, it stops the scroll. */
function move(x: number, y: number): boolean {
  if (!from) return false;
  const [dx, dy] = [x - from.x, y - from.y];
  if (!pulling.value) {
    if (Math.max(Math.abs(dx), Math.abs(dy)) < DECIDE_PX) return false;
    if (dy <= Math.abs(dx)) {
      from = null;
      return false;
    }
    pulling.value = true;
  }
  pulled.value = Math.max(0, dy);
  return true;
}

function end() {
  if (pulling.value && pulled.value > CLOSE_PX) emit("close");
  else pulled.value = 0;
  pulling.value = false;
  from = null;
}

function touchStart(event: TouchEvent) {
  const touch = event.touches[0];
  if (event.touches.length === 1) start(touch.clientX, touch.clientY, event.target);
  else from = null;
}

function touchMove(event: TouchEvent) {
  const touch = event.touches[0];
  if (move(touch.clientX, touch.clientY) && event.cancelable) event.preventDefault();
}

// A mouse pulls by the handle only: elsewhere it clicks and selects.
function mouseDown(event: PointerEvent) {
  if (event.pointerType !== "mouse") return;
  start(event.clientX, event.clientY, event.target);
  (event.currentTarget as Element).setPointerCapture?.(event.pointerId);
}

function mouseMove(event: PointerEvent) {
  if (event.pointerType === "mouse") move(event.clientX, event.clientY);
}

function mouseUp(event: PointerEvent) {
  if (event.pointerType === "mouse") end();
}
</script>

<template>
  <section
    class="sheet"
    :class="{ pulling }"
    :style="{ '--sheet': color, translate: pulled ? `0 ${pulled}px` : undefined }"
    :aria-label="label"
    v-on="
      pull ? { touchstart: touchStart, touchmove: touchMove, touchend: end, touchcancel: end } : {}
    "
  >
    <div
      class="handle"
      aria-hidden="true"
      v-on="pull ? { pointerdown: mouseDown, pointermove: mouseMove, pointerup: mouseUp } : {}"
    >
      <span></span>
    </div>
    <slot name="header" />
    <div ref="body" class="body">
      <slot />
    </div>
  </section>
</template>

<style scoped>
.sheet {
  display: flex;
  flex-direction: column;
  min-height: 0;
  background: var(--sheet-bg);
  border-top: 1px solid color-mix(in srgb, var(--sheet) 55%, transparent);
  border-radius: 14px 14px 0 0;
  box-shadow: 0 -8px 24px rgba(0, 0, 0, 0.45);
  /* Settling back; transform is the shell's rise, which must stay. */
  transition:
    translate 0.15s ease-out,
    transform 0.2s ease-out;
}

/* Under the finger: no easing, it follows. */
.pulling {
  transition: transform 0.2s ease-out;
}

.handle {
  flex: none;
  display: flex;
  justify-content: center;
  padding: 6px 0 2px;
  touch-action: none;
}

.handle span {
  width: 40px;
  height: 4px;
  border-radius: 2px;
  background: var(--muted);
  opacity: 0.6;
}

.body {
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 8px 10px 10px;
  border-top: 1px solid var(--line);
}
</style>
