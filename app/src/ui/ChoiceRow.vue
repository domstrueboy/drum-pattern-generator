<script setup lang="ts" generic="T">
// One of several: a button an option, the chosen one marked. It says
// which was pressed; the parent decides what that does. Whatever goes
// beside the options - a range, a note - comes in the slot.
const props = withDefaults(
  defineProps<{
    options: readonly T[];
    /** The chosen option; `null` when none is. */
    value: T | null;
    label: (option: T) => string;
    /** Tells options apart, for those that aren't plain strings or numbers. */
    keyOf?: (option: T) => string;
    /** How the chosen one looks: picked (`chosen`), or on, in amber. */
    tone?: "chosen" | "on";
    /** 40 px square buttons, for short labels: all, or those it says. */
    square?: boolean | ((option: T) => boolean);
    disabled?: (option: T) => boolean;
    /** One under another rather than in a line. */
    column?: boolean;
    /** Closer together, for a row of square buttons. */
    dense?: boolean;
    /** A grid this many options wide, every option as wide. */
    columns?: number;
  }>(),
  { tone: "chosen", square: false, column: false, dense: false },
);
const emit = defineEmits<{ choose: [option: T] }>();

const key = (option: T) => (props.keyOf ? props.keyOf(option) : String(option));
const isChosen = (option: T) => props.value !== null && key(props.value) === key(option);
const isSquare = (option: T) =>
  typeof props.square === "function" ? props.square(option) : props.square;
</script>

<template>
  <div
    class="choices"
    :class="{ column, dense, grid: columns }"
    :style="columns ? { gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))` } : undefined"
    role="group"
  >
    <button
      v-for="option in options"
      :key="key(option)"
      :class="{ [tone]: isChosen(option), square: isSquare(option) }"
      :aria-pressed="isChosen(option)"
      :disabled="disabled?.(option)"
      @click="emit('choose', option)"
    >
      {{ label(option) }}
    </button>
    <slot />
  </div>
</template>

<style scoped>
.choices {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}

.dense {
  flex-wrap: nowrap;
  gap: 4px;
}

.grid {
  display: grid;
}

/* A long name in a grid cell: cut short, the cell as wide as the rest. */
.grid button {
  min-width: 0;
  padding: 0 4px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* Five names in a row (Sound's fill): smaller type. */
.grid.dense button {
  font-size: 13px;
}

.column {
  flex-direction: column;
  align-items: flex-start;
}

/* A parent may widen every option alike (Bar skip's columns). */
button {
  min-width: var(--choice-width, 40px);
}
</style>
