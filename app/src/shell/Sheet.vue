<script setup lang="ts">
// A sheet: risen from the bottom over the screen, as tall as what it holds
// and no taller than its place - past that, it scrolls. Pulled down
// anywhere it closes, as ✕ and Back do (useSheetPull).
import { ref } from "vue";
import { useSheetPull } from "../composables/useSheetPull";

/** `pull`: a pull down closes it - off where it isn't risen from below. */
defineProps<{ color: string; label: string; pull?: boolean }>();
const emit = defineEmits<{ close: [] }>();

const body = ref<HTMLElement | null>(null);
const { pulled, pulling, sheetListeners, handleListeners } = useSheetPull({
  body,
  close: () => emit("close"),
});
</script>

<template>
  <section
    class="sheet"
    :class="{ pulling }"
    :style="{ '--sheet': color, translate: pulled ? `0 ${pulled}px` : undefined }"
    :aria-label="label"
    v-bind="pull ? sheetListeners : {}"
  >
    <div class="handle" aria-hidden="true" v-bind="pull ? handleListeners : {}">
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
}
</style>
