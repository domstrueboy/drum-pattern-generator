<script setup lang="ts">
// Metronome: on/off, BPM by 5 or by 1 - held, each keeps stepping - clicks
// a beat, and its sound - each press of the sound button steps to the
// next.
import { useLabels } from "../labels";
import type { SessionState, Subdivision } from "../session";
import { useHold } from "../useHold";
import { useSession } from "../useSession";

defineProps<{ s: SessionState }>();
const { send } = useSession();
const t = useLabels();
const hold = useHold();
const subdivisions: Subdivision[] = ["4", "8", "8t", "16"];

function nudge(by: number) {
  return hold(() => send({ type: "nudgeBpm", by }));
}
</script>

<template>
  <div class="row">
    <button
      class="wide"
      :class="{ on: s.metronome }"
      @click="send({ type: 'metronome' })"
    >
      {{ t.metronome }}
    </button>
    <div class="group bpm">
      <button class="square" :aria-label="t.muchLess" v-bind="nudge(-5)">–5</button>
      <button class="square" :aria-label="t.less" v-bind="nudge(-1)">–</button>
      <span class="value">{{ Math.round(s.bpm) }}</span>
      <button class="square" :aria-label="t.more" v-bind="nudge(1)">+</button>
      <button class="square" :aria-label="t.muchMore" v-bind="nudge(5)">+5</button>
      <span class="caption">{{ t.bpm }}</span>
    </div>
    <div class="group">
      <button
        v-for="value in subdivisions"
        :key="value"
        class="square"
        :class="{ on: s.subdivision === value }"
        @click="send({ type: 'subdivision', value })"
      >
        {{ t.subdivisions[value] }}
      </button>
    </div>
    <button class="wide" @click="send({ type: 'metronomeSound' })">
      🔊 {{ t.clickSounds[s.metronomeSound] }}
    </button>
  </div>
</template>

<style scoped>
/* A held finger repeats; a drag is a scroll, which ends the hold. */
.bpm button {
  touch-action: manipulation;
}

.value {
  width: 48px;
  text-align: center;
  font-family: ui-monospace, monospace;
  font-size: 20px;
}
</style>
