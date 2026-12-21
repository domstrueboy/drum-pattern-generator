<script setup lang="ts">
// A line icon in the text's colour: Edit's pencil, the metronome, the
// drums. Decoration: the button it's on carries the name. Its strokes are
// one path, so where they cross a see-through colour isn't laid twice.
import { computed } from "vue";

const props = withDefaults(defineProps<{ name: "edit" | "metronome" | "drums"; size?: number }>(), {
  size: 22,
});

const PATHS = {
  edit: ["M4 20l1-5L16 4l4 4L9 19z", "M13 7l4 4"],
  metronome: ["M8 21h8l-3-17h-2z", "M12 15l5-8"],
  drums: [
    "M4 8c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3z",
    "M4 8v8c0 1.7 3.6 3 8 3s8-1.3 8-3V8",
    "M8 10.7v6.5M16 10.7v6.5",
  ],
};
const path = computed(() => PATHS[props.name].join(" "));
</script>

<template>
  <svg class="icon" viewBox="0 0 24 24" :width="size" :height="size" aria-hidden="true">
    <path :d="path" />
  </svg>
</template>

<style scoped>
.icon {
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
