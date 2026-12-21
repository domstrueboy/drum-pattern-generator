<script setup lang="ts">
// A part's button: its name (or icon) in its colour, its level a fill
// rising from the bottom. A tap opens it; a slide up or down sets the
// level, with a bubble showing it. A part without a level takes taps
// only. It says what was done; the parent sends.
import { computed } from "vue";
import { useLevelDrag } from "../composables/useLevelDrag";
import { useLabels } from "../labels";

const props = defineProps<{
  label: string;
  color: string;
  /** 0 to 1; `null` for a part without a level. */
  level: number | null;
  /** Its sheet is open. */
  selected?: boolean;
  /** Not heard now: muted, or turned off. */
  quiet?: boolean;
}>();
const emit = defineEmits<{ open: []; level: [level: number] }>();
const t = useLabels();

const { listeners, sliding } = useLevelDrag({
  level: () => props.level,
  tap: () => emit("open"),
  slide: (level) => emit("level", level),
});

const shown = computed(() => sliding.value ?? props.level);
const percent = (level: number) => Math.round(level * 100);
const name = computed(() =>
  shown.value === null ? props.label : t.levelOf(props.label, percent(shown.value)),
);
</script>

<template>
  <button
    class="part"
    :class="{ selected, quiet }"
    :style="{ '--part': color }"
    :aria-label="name"
    :aria-expanded="selected"
    data-drag
    v-bind="listeners"
  >
    <span class="well">
      <span v-if="shown !== null" class="fill" :style="{ height: `${percent(shown)}%` }"></span>
    </span>
    <span class="name"><slot>{{ label }}</slot></span>
    <span v-if="sliding !== null" class="bubble" aria-hidden="true">{{ percent(sliding) }}%</span>
  </button>
</template>

<style scoped>
/* A slide on it sets the level: the page mustn't take it for a scroll. */
.part {
  position: relative;
  flex: 1;
  min-width: 0;
  min-height: 44px;
  padding: 0 2px;
  border: 2px solid var(--part);
  background: var(--button);
  color: var(--part);
  font-size: 13px;
  font-weight: 700;
  touch-action: none;
}

.selected {
  border-width: 3px;
  background: color-mix(in srgb, var(--part) 14%, var(--button));
}

.quiet {
  opacity: 0.45;
}

.well {
  position: absolute;
  inset: 0;
  border-radius: inherit;
  overflow: hidden;
  pointer-events: none;
}

.fill {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  background: var(--part);
  opacity: 0.3;
}

/* A long name takes a second line (Хай-/хет), then an ellipsis. */
.name {
  position: relative;
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
  line-height: 1.15;
  text-align: center;
}

.bubble {
  position: absolute;
  left: 50%;
  bottom: calc(100% + 6px);
  z-index: 2;
  transform: translateX(-50%);
  padding: 2px 8px;
  border-radius: 6px;
  background: var(--part);
  color: var(--bg);
  font-size: 15px;
  pointer-events: none;
}
</style>
