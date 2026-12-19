<script setup lang="ts">
// Random, in a frame under the count it shapes: what it does, its own
// count where it counts over the whole pattern, then ◀ Random n/m ▶ - a
// fresh variant each press, back and forward through those heard. What
// only Random uses (Density) comes in the slot. It says what was pressed;
// the parent sends.
import type { RandomStep, RandomView } from "../domain/session";
import { useLabels } from "../labels";
import Frame from "./Frame.vue";
import Stepper from "./Stepper.vue";

const props = defineProps<{
  caption?: string;
  color: string;
  random: RandomView;
  /** Its count over the whole pattern; none where it follows the count above. */
  count?: number | null;
  countMin?: number;
  countMax?: number;
  disabled?: boolean;
  /** A line under it, while it says something. */
  note?: string | null;
}>();
const emit = defineEmits<{ step: [step: RandomStep]; count: [count: number] }>();
const t = useLabels();

const atFirst = () => props.disabled || !props.random.on || props.random.index === 0;
const atLast = () =>
  props.disabled || !props.random.on || props.random.index >= props.random.heard - 1;
</script>

<template>
  <Frame :color="color">
    <span v-if="caption" class="caption">{{ caption }}</span>
    <div class="row-of">
      <Stepper
        v-if="count != null"
        :value="count"
        :min="countMin ?? 1"
        :max="countMax ?? count"
        :label="caption ?? t.random"
        @change="(n) => emit('count', n)"
      />
      <button
        class="square"
        :aria-label="t.previousVariant"
        :disabled="atFirst()"
        @click="emit('step', 'back')"
      >
        ◀
      </button>
      <button
        class="random"
        :class="{ on: random.on }"
        :disabled="disabled"
        @click="emit('step', 'fresh')"
      >
        <span>{{ t.random }}</span>
        <span v-if="random.on" class="heard">{{ random.index + 1 }}/{{ random.heard }}</span>
      </button>
      <button
        class="square"
        :aria-label="t.nextVariant"
        :disabled="atLast()"
        @click="emit('step', 'forward')"
      >
        ▶
      </button>
    </div>
    <slot />
    <span v-if="note" class="caption note">{{ note }}</span>
  </Frame>
</template>

<style scoped>
.caption {
  font-size: 13px;
}

.row-of {
  display: flex;
  align-items: center;
  gap: 6px;
}

/* The count of variants heard goes under the name, so a long name fits. */
.random {
  flex: 1;
  min-width: 0;
  padding: 0 4px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  line-height: 1.15;
}

.heard {
  font-size: 12px;
}

.note {
  font-size: 12px;
}
</style>
