<script setup lang="ts">
// A part's button: its name (or icon) in its colour in the middle, its
// level small under it ("70%") - a hint that it's set here - and again as
// a fill rising from the bottom. Its
// sheet open, it's filled in its colour. A tap opens it; a slide up or
// down sets the level, with a bubble showing it. A part without a level
// takes taps only. It says what was done; the parent sends.
import { computed } from "vue";
import { useLevelDrag } from "../composables/useLevelDrag";
import { useLabels } from "../labels";

const props = defineProps<{
  label: string;
  color: string;
  /** Its fill and ink while its sheet is open: soft, not its colour. */
  fill: string;
  ink: string;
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
    :style="{ '--part': color, '--part-fill': fill, '--part-ink': ink }"
    :aria-label="name"
    :aria-expanded="selected"
    data-drag
    v-bind="listeners"
  >
    <span class="well">
      <span v-if="shown !== null" class="fill" :style="{ height: `${percent(shown)}%` }"></span>
    </span>
    <span class="level" aria-hidden="true">{{ shown === null ? "" : `${percent(shown)}%` }}</span>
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
  min-height: 56px;
  padding: 0 1px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--button);
  color: var(--part);
  font-size: 13px;
  font-weight: 700;
  touch-action: none;
  border-radius: var(--round);
}

/* Round corners: a circle, like a drum seen from above, no wider than
 * its row is tall. The name and the level under it are one block in the
 * middle, so a name on two lines (Хай-/хет *) pushes the level down
 * rather than running into it, and stays inside the circle. */
:root[data-corners="circle"] .part {
  justify-self: center;
  width: min(100%, 60px);
  min-height: 0;
  aspect-ratio: 1;
  flex-direction: column;
  gap: 1px;
}

/* No wider than the circle is near its top line: a longer name breaks
 * at its hyphen rather than running past the edge; a word that can't
 * break (Малый) keeps its whole width. */
:root[data-corners="circle"] .name {
  max-width: 78%;
  min-width: min-content;
  font-size: 12px;
  line-height: 1.1;
}

:root[data-corners="circle"] .level {
  position: relative;
  bottom: auto;
  order: 1;
  line-height: 1;
}

/* Its sheet open: filled softly in its colour - a step into the
 * background on a dark theme, a tint with deep ink on a light one - the
 * level a band a shade off it (--level-band). */
.selected {
  background: var(--part-fill);
  color: var(--part-ink);
}

/* Not heard: the name and the level's fill dim; the level's number
 * stays readable, so a muted part still says where it's set. */
.quiet .name,
.quiet .well {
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

.selected .fill {
  background: var(--level-band);
  opacity: 1;
}

/* Under the name, out of its way: the name stays in the middle. */
.level {
  position: absolute;
  bottom: 3px;
  left: 0;
  right: 0;
  text-align: center;
  font-size: 10px;
  font-weight: 400;
  color: var(--muted);
}

/* Open, the level is in the button's ink, as the name is. */
.selected .level {
  color: inherit;
  opacity: 0.85;
}

/* A long name takes a second line (Хай-/хет), then an ellipsis. */
.name {
  position: relative;
  max-width: 100%;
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
  border-radius: var(--radius);
  background: var(--part);
  color: var(--bg);
  font-size: 15px;
  pointer-events: none;
}
</style>
