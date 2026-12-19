<script setup lang="ts">
// Metronome: its title and BPM by 5 or by 1 - held, each keeps stepping -
// then clicks a beat and its sound, each press of the sound button
// stepping to the next. The Metronome toggle under Start turns it on
// and off.
import { useHold } from "../composables/useHold";
import type { Subdivision } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const hold = useHold();
const subdivisions: Subdivision[] = ["4", "8", "8t", "16"];

function nudge(by: number) {
  return hold(() => send({ type: "nudgeBpm", by }));
}
</script>

<template>
  <div class="row metronome">
    <div class="line">
      <span class="title">{{ t.metronome }}</span>
      <div class="group bpm">
        <button class="square" :aria-label="t.muchLess" v-bind="nudge(-5)">–5</button>
        <button class="square" :aria-label="t.less" v-bind="nudge(-1)">–</button>
        <span class="value">
          <span class="number">{{ Math.round(s.bpm) }}</span>
          <span class="caption">{{ t.bpm }}</span>
        </span>
        <button class="square" :aria-label="t.more" v-bind="nudge(1)">+</button>
        <button class="square" :aria-label="t.muchMore" v-bind="nudge(5)">+5</button>
      </div>
    </div>
    <div class="line">
      <ChoiceRow
        :options="subdivisions"
        :value="s.subdivision"
        :label="(value) => t.subdivisions[value]"
        tone="on"
        square
        dense
        @choose="(value) => send({ type: 'subdivision', value })"
      />
      <button class="wide" @click="send({ type: 'metronomeSound' })">
        🔊 {{ t.clickSounds[s.metronomeSound] }}
      </button>
    </div>
  </div>
</template>

<style scoped>
/* A band in the metronome's colour, apart from the rows around it. */
.metronome {
  background: color-mix(in srgb, var(--on) 8%, var(--row));
  border-top: 1px solid color-mix(in srgb, var(--on) 40%, transparent);
  border-bottom-color: color-mix(in srgb, var(--on) 40%, transparent);
}

/* The row breaks only between its halves: on/off with the tempo, then
   the clicks - two lines on a phone, one where there's room. */
.line {
  display: flex;
  align-items: center;
  gap: 6px;
}

.title {
  min-width: 80px;
  font-size: 14px;
  font-weight: 600;
}

/* A held finger repeats; a drag is a scroll, which ends the hold. */
.bpm button {
  touch-action: manipulation;
}

.value {
  width: 44px;
  display: flex;
  flex-direction: column;
  align-items: center;
  line-height: 1.05;
}

.number {
  font-family: ui-monospace, monospace;
  font-size: 20px;
}

.value .caption {
  font-size: 10px;
}
</style>
