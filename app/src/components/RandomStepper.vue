<script setup lang="ts">
// Random: a fresh variant each press, and back and forward through the
// ones heard. The session keeps them; this shows which one plays.
import { useLabels } from "../labels";
import type { RandomPart, RandomStep, RandomView } from "../session";
import { useSession } from "../useSession";

const props = defineProps<{ part: RandomPart; random: RandomView; disabled?: boolean }>();
const { send } = useSession();
const t = useLabels();

function press(step: RandomStep) {
  send({ type: "random", part: props.part, step });
}
</script>

<template>
  <div class="group" role="group" :aria-label="t.random">
    <button
      class="square"
      :aria-label="t.previousVariant"
      :disabled="disabled || !random.on || random.index === 0"
      @click="press('back')"
    >
      ◀
    </button>
    <button class="wide" :class="{ on: random.on }" :disabled="disabled" @click="press('fresh')">
      {{ t.random }}
      <template v-if="random.on">{{ random.index + 1 }}/{{ random.heard }}</template>
    </button>
    <button
      class="square"
      :aria-label="t.nextVariant"
      :disabled="disabled || !random.on || random.index >= random.heard - 1"
      @click="press('forward')"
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
