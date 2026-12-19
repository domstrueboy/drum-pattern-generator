<script setup lang="ts">
// Hi-hat: the pulse in three columns (straight, triplet, dotted) with the
// swing of the 8ths and of the 16ths in their rows - Reset, Swing and
// Shuffle under each, and a caption while nothing would move - accents on
// the beats or the и, and in one frame Random - a fresh variant each press,
// back and forward through those heard - and Density, which only Random
// uses.
import { markedLabel } from "../domain/parts";
import type { HiHatAccents, Pulse, SwingNotes } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import Field from "../ui/Field.vue";
import Frame from "../ui/Frame.vue";
import MenuPanel from "./MenuPanel.vue";
import RandomStepper from "./RandomStepper.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();

// Row by row, so the columns read 4 8 16 | swing | 4т 8т 16т | 4. 8.
type Cell = { pulse: Pulse } | { swing: SwingNotes } | null;
const cells: Cell[] = [
  { pulse: "4" }, null, { pulse: "4t" }, { pulse: "4." },
  { pulse: "8" }, { swing: "eighths" }, { pulse: "8t" }, { pulse: "8." },
  { pulse: "16" }, { swing: "sixteenths" }, { pulse: "16t" }, null,
];
const accents: HiHatAccents[] = ["off", "beats", "offbeats"];

function swing(notes: SwingNotes, place: number) {
  send({ type: "swing", notes, place });
}

function slid(notes: SwingNotes, event: Event) {
  swing(notes, Number((event.target as HTMLInputElement).value));
}

/** Whether the slider sits on a button's place - f32 both, sent as is. */
function at(notes: SwingNotes, place: number) {
  return Math.abs(s.value.swing[notes] - place) < 1e-4;
}

/** Whether the groove has a note this slider would move; a caption if not. */
function moves(notes: SwingNotes) {
  return notes === "eighths" ? s.value.swing.eighthsMove : s.value.swing.sixteenthsMove;
}

function percent(notes: SwingNotes) {
  return `${Math.round(s.value.swing[notes] * 100)}%`;
}

function density(event: Event) {
  send({ type: "density", percent: Number((event.target as HTMLInputElement).value) });
}
</script>

<template>
  <MenuPanel :title="markedLabel(t, s, 'hiHat')" color="var(--hi-hat)">
    <Field :caption="t.pulse">
      <div class="pulses">
        <template v-for="(c, i) in cells" :key="i">
          <button
            v-if="c && 'pulse' in c"
            class="square"
            :class="{ chosen: s.hiHat.pulse === c.pulse }"
            @click="send({ type: 'pulse', value: c.pulse })"
          >
            {{ t.pulses[c.pulse] }}
          </button>
          <div v-else-if="c" class="swing">
            <div class="slider">
              <input
                type="range"
                :min="s.limits.swingStraight"
                :max="s.limits.swingDotted"
                step="any"
                :value="s.swing[c.swing]"
                :aria-label="t.swingSlider(c.swing === 'eighths' ? '8' : '16')"
                @input="slid(c.swing, $event)"
              />
              <span class="caption percent">{{ percent(c.swing) }}</span>
            </div>
            <div class="presets">
              <button
                :disabled="at(c.swing, s.limits.swingStraight)"
                @click="swing(c.swing, s.limits.swingStraight)"
              >
                {{ t.swingReset }}
              </button>
              <button
                :class="{ chosen: at(c.swing, s.limits.swingTriplet) }"
                @click="swing(c.swing, s.limits.swingTriplet)"
              >
                {{ t.swing }}
              </button>
              <button
                :class="{ chosen: at(c.swing, s.limits.swingDotted) }"
                @click="swing(c.swing, s.limits.swingDotted)"
              >
                {{ t.shuffle }}
              </button>
            </div>
            <span v-if="!moves(c.swing)" class="caption">{{ t.swingIdle }}</span>
          </div>
          <span v-else></span>
        </template>
      </div>
    </Field>
    <Field :caption="t.accents">
      <ChoiceRow
        :options="accents"
        :value="s.hiHat.accents"
        :label="(a) => t.hiHatAccents[a]"
        @choose="(a) => send({ type: 'hiHatAccents', accents: a })"
      />
    </Field>
    <Frame color="var(--hi-hat)">
      <Field :caption="t.random">
        <RandomStepper part="hiHat" :random="s.hiHat.random" />
      </Field>
      <Field as="label" :caption="`${t.density} ${s.hiHat.density}%`">
        <input
          class="density"
          type="range"
          min="0"
          max="100"
          step="5"
          :value="s.hiHat.density"
          @change="density"
        />
      </Field>
    </Frame>
  </MenuPanel>
</template>

<style scoped>
.pulses {
  display: grid;
  grid-template-columns: 48px minmax(150px, 1fr) 48px 48px;
  align-items: start;
  gap: 6px;
}

.pulses button.square {
  width: 48px;
}

.swing {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.slider {
  display: flex;
  align-items: center;
  gap: 4px;
}

.slider input {
  flex: 1;
  min-width: 0;
  height: 40px;
  margin: 0;
  accent-color: var(--hi-hat);
}

.percent {
  width: 32px;
  text-align: right;
}

.presets {
  display: flex;
  gap: 4px;
}

.presets button {
  flex: 1;
  min-width: 0;
  padding: 0 2px;
  font-size: 14px;
}

.density {
  height: 40px;
  margin: 0;
  accent-color: var(--hi-hat);
}
</style>
