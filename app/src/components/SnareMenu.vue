<script setup lang="ts">
// Snare: the time feel; extra accents, Generate repeating one bar's and
// Random giving each bar its own; ghost notes, Generate repeating one
// bar's a level harder each press, and in a frame Random's count spread
// over the whole pattern, at the level reached.
import { markedLabel } from "../domain/parts";
import type { Feel } from "../domain/session";
import { countLabel, useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import Field from "../ui/Field.vue";
import Frame from "../ui/Frame.vue";
import Stepper from "../ui/Stepper.vue";
import MenuPanel from "./MenuPanel.vue";
import RandomStepper from "./RandomStepper.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const feels: Feel[] = ["basic", "half", "double"];
const accents = [0, 1, 2, 3, 4];
/** Accents past the buttons - taps can place more - show as a number. */
const MOST = accents[accents.length - 1];
</script>

<template>
  <MenuPanel :title="markedLabel(t, s, 'snare')" color="var(--snare)">
    <Field :caption="t.feel">
      <ChoiceRow
        :options="feels"
        :value="s.snare.feel"
        :label="(f) => t.feels[f]"
        @choose="(feel) => send({ type: 'feel', feel })"
      />
    </Field>
    <Field :caption="t.extraAccents">
      <ChoiceRow
        :options="accents"
        :value="s.snare.accents.high"
        :label="(n) => (n === 0 ? t.none : String(n))"
        :square="(n) => n > 0"
        @choose="(count) => send({ type: 'accents', count })"
      >
        <span
          v-if="s.snare.accents.low < s.snare.accents.high || s.snare.accents.high > MOST"
          class="level"
        >
          {{ countLabel(s.snare.accents.low, s.snare.accents.high) }}
        </span>
      </ChoiceRow>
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
    </Field>
    <Field :caption="t.ghosts">
      <div class="options">
        <Stepper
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
    </Field>
    <Frame color="var(--snare)">
      <Field :caption="t.wholePattern">
        <div class="options">
          <Stepper
            :value="s.snare.ghostRandomCount"
            :min="1"
            :max="s.limits.count"
            :label="t.wholePattern"
            @change="(count) => send({ type: 'ghostRandomCount', count })"
          />
          <RandomStepper part="ghosts" :random="s.snare.ghostRandom" />
        </div>
      </Field>
    </Frame>
  </MenuPanel>
</template>
