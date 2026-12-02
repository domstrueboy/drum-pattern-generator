<script setup lang="ts">
// Random: a fresh variant each press, and back and forward through the
// ones heard. The session keeps them; this shows which one plays.
import { useLabels } from "../labels";

defineProps<{ on: boolean; index: number; heard: number }>();
const emit = defineEmits<{ fresh: []; back: []; forward: [] }>();
const t = useLabels();
</script>

<template>
  <div class="group" role="group" :aria-label="t.random">
    <button
      class="square"
      :aria-label="t.previousVariant"
      :disabled="!on || index === 0"
      @click="emit('back')"
    >
      ◀
    </button>
    <button class="wide" :class="{ on }" @click="emit('fresh')">
      {{ t.random }}
      <template v-if="on">{{ index + 1 }}/{{ heard }}</template>
    </button>
    <button
      class="square"
      :aria-label="t.nextVariant"
      :disabled="!on || index >= heard - 1"
      @click="emit('forward')"
    >
      ▶
    </button>
  </div>
</template>

<style scoped>
button:disabled {
  opacity: 0.35;
}
</style>
