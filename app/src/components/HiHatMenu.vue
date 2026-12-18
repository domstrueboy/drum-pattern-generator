<script setup lang="ts">
// Hi-hat: the pulse in three columns (straight, triplet, dotted) with the
// swing of the 8ths and of the 16ths in their rows - Reset, Swing and
// Shuffle under each, and a caption while nothing would move - accents on
// the beats or the и, and in one frame Random - a fresh variant each press,
// back and forward through those heard - and Density, which only Random
// uses.
import { markedLabel } from "../instruments";
import { useLabels } from "../labels";
import type { HiHatAccents, Pulse, SessionState, SwingNotes } from "../session";
import { useSession } from "../useSession";
import MenuPanel from "./MenuPanel.vue";
import RandomStepper from "./RandomStepper.vue";

const props = defineProps<{ s: SessionState }>();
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
  return Math.abs(props.s.swing[notes] - place) < 1e-4;
}

/** Whether the groove has a note this slider would move; a caption if not. */
function moves(notes: SwingNotes) {
  return notes === "eighths" ? props.s.swing.eighthsMove : props.s.swing.sixteenthsMove;
}

function percent(notes: SwingNotes) {
  return `${Math.round(props.s.swing[notes] * 100)}%`;
}

function density(event: Event) {
  send({ type: "density", percent: Number((event.target as HTMLInputElement).value) });
}
</script>

<template>
  <MenuPanel :title="markedLabel(t, s, 'hiHat')" color="var(--hi-hat)">
    <div class="field">
      <span class="caption">{{ t.pulse }}</span>
      <div class="pulses">
        <template v-for="(c, i) in cells" :key="i">
          <button
            v-if="c && 'pulse' in c"
            class="square"
            :class="{ selected: s.hiHat.pulse === c.pulse }"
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
                :class="{ selected: at(c.swing, s.limits.swingTriplet) }"
                @click="swing(c.swing, s.limits.swingTriplet)"
              >
                {{ t.swing }}
              </button>
              <button
                :class="{ selected: at(c.swing, s.limits.swingDotted) }"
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
    </div>
    <div class="field">
      <span class="caption">{{ t.accents }}</span>
      <div class="options">
        <button
          v-for="a in accents"
          :key="a"
          :class="{ selected: s.hiHat.accents === a }"
          @click="send({ type: 'hiHatAccents', accents: a })"
        >
          {{ t.hiHatAccents[a] }}
        </button>
      </div>
    </div>
    <div class="frame">
      <div class="field">
        <span class="caption">{{ t.random }}</span>
        <RandomStepper part="hiHat" :random="s.hiHat.random" />
      </div>
      <label class="field">
        <span class="caption">{{ t.density }} {{ s.hiHat.density }}%</span>
        <input
          class="density"
          type="range"
          min="0"
          max="100"
          step="5"
          :value="s.hiHat.density"
          @change="density"
        />
      </label>
    </div>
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
