<script setup lang="ts">
// A sheet: risen from the bottom over the screen, as tall as what it holds
// and no taller than its place - past that, it scrolls. Its handle pulled
// down closes it, as ✕ and Back do.
defineProps<{ color: string; label: string }>();
const emit = defineEmits<{ close: [] }>();

/** How far, in CSS px, the handle is pulled down to close the sheet. */
const PULL_PX = 60;
let from: number | null = null;

function down(event: PointerEvent) {
  from = event.clientY;
  (event.currentTarget as Element).setPointerCapture?.(event.pointerId);
}

function up(event: PointerEvent) {
  if (from !== null && event.clientY - from > PULL_PX) emit("close");
  from = null;
}
</script>

<template>
  <section class="sheet" :style="{ '--sheet': color }" :aria-label="label">
    <div
      class="handle"
      aria-hidden="true"
      @pointerdown="down"
      @pointerup="up"
      @pointercancel="from = null"
    >
      <span></span>
    </div>
    <slot name="header" />
    <div class="body">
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
}

/* Pulled down, it closes: the page mustn't take it for a scroll. */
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
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 10px 12px 12px;
  border-top: 1px solid var(--line);
}
</style>
