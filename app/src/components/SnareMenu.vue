<script setup lang="ts">
// Snare: the time feel; extra accents, Generate repeating one bar's and
// Random giving each bar its own; ghost notes, Generate repeating one
// bar's a level harder each press, and in a frame Random's count spread
// over the whole pattern, at the level reached.
import { markedLabel } from "../instruments";
import { countLabel, useLabels } from "../labels";
import type { Feel, SessionState } from "../session";
import { useSession } from "../useSession";
import CountStepper from "./CountStepper.vue";
import MenuPanel from "./MenuPanel.vue";
import RandomStepper from "./RandomStepper.vue";

defineProps<{ s: SessionState }>();
const { send } = useSession();
const t = useLabels();
const feels: Feel[] = ["basic", "half", "double"];
const accents = [0, 1, 2, 3, 4];
/** Accents past the buttons - taps can place more - show as a number. */
const MOST = accents[accents.length - 1];
</script>

<template>
  <MenuPanel :title="markedLabel(t, s, 'snare')" color="var(--snare)">
    <div class="field">
      <span class="caption">{{ t.feel }}</span>
      <div class="options">
        <button
          v-for="f in feels"
          :key="f"
          :class="{ selected: s.snare.feel === f }"
          @click="send({ type: 'feel', feel: f })"
        >
          {{ t.feels[f] }}
        </button>
      </div>
    </div>
    <div class="field">
      <span class="caption">{{ t.extraAccents }}</span>
      <div class="options">
        <button
          v-for="n in accents"
          :key="n"
          :class="{ selected: s.snare.accents.high === n, square: n > 0 }"
          @click="send({ type: 'accents', count: n })"
        >
          {{ n === 0 ? t.none : n }}
        </button>
        <span
          v-if="s.snare.accents.low < s.snare.accents.high || s.snare.accents.high > MOST"
          class="level"
        >
          {{ countLabel(s.snare.accents.low, s.snare.accents.high) }}
        </span>
      </div>
      <div class="options">
        <button :disabled="s.snare.accents.high === 0" @click="send({ type: 'generateAccents' })">
          {{ t.generate }}
        </button>
        <RandomStepper
          part="accents"
          :random="s.snare.accentRandom"
          :disabled="s.snare.accents.high === 0"
        />
      </div>
    </div>
    <div class="field">
      <span class="caption">{{ t.ghosts }}</span>
      <div class="options">
        <CountStepper
          :value="s.snare.ghosts"
          :min="0"
          :max="s.limits.count"
          :label="t.ghosts"
          @change="(count) => send({ type: 'ghosts', count })"
        />
        <button :disabled="s.snare.ghosts === 0" @click="send({ type: 'generateGhosts' })">
          {{ t.generate }}
        </button>
        <span class="level">
          {{ t.difficulty }} {{ s.snare.ghostLevel }}/{{ s.limits.ghostLevels }}
        </span>
      </div>
    </div>
    <div class="frame">
      <div class="field">
        <span class="caption">{{ t.wholePattern }}</span>
        <div class="options">
          <CountStepper
            :value="s.snare.ghostRandomCount"
            :min="1"
            :max="s.limits.count"
            :label="t.wholePattern"
            @change="(count) => send({ type: 'ghostRandomCount', count })"
          />
          <RandomStepper part="ghosts" :random="s.snare.ghostRandom" />
        </div>
      </div>
    </div>
  </MenuPanel>
</template>
