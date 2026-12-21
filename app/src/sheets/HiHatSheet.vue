<script setup lang="ts">
// Hi-hat: the pulse in one row - the note, then a triplet or dotted mark
// on it - the swing of the 8ths and of the 16ths, each with Reset, Swing
// and Shuffle and a note while nothing would move, accents on the beats
// or the &, and Random in a frame with Density, which only Random uses.
// Captions sit beside their controls where the row has room (Accents'
// names need its width), so it fits a phone unscrolled.
import { computed } from "vue";
import { MARKS, NOTES, allows, split, withMark, withNote } from "../domain/pulse";
import type { HiHatAccents, Pulse, SwingNotes } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import Field from "../ui/Field.vue";
import RandomFrame from "../ui/RandomFrame.vue";
import Slider from "../ui/Slider.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const accents: HiHatAccents[] = ["off", "beats", "offbeats"];
const swings: { notes: SwingNotes; name: string }[] = [
  { notes: "eighths", name: "8" },
  { notes: "sixteenths", name: "16" },
];

const pulse = computed(() => split(s.value.hiHat.pulse));

function choose(value: Pulse) {
  if (value !== s.value.hiHat.pulse) send({ type: "pulse", value });
}

function swing(notes: SwingNotes, place: number) {
  send({ type: "swing", notes, place });
}

/** Whether the slider sits on a button's place - f32 both, sent as is. */
function at(notes: SwingNotes, place: number) {
  return Math.abs(s.value.swing[notes] - place) < 1e-4;
}

/** Whether the groove has a note this slider would move; a caption if not. */
function moves(notes: SwingNotes) {
  return notes === "eighths" ? s.value.swing.eighthsMove : s.value.swing.sixteenthsMove;
}
</script>

<template>
  <Field :caption="t.pulse" inline>
    <div class="pulse" role="group" :aria-label="t.pulse">
      <button
        v-for="note in NOTES"
        :key="note"
        :class="{ chosen: pulse.note === note }"
        :aria-pressed="pulse.note === note"
        @click="choose(withNote(s.hiHat.pulse, note))"
      >
        {{ note }}
      </button>
      <span class="divider"></span>
      <button
        v-for="mark in MARKS"
        :key="mark"
        class="mark"
        :class="{ chosen: pulse.mark === mark }"
        :aria-pressed="pulse.mark === mark"
        :aria-label="t.pulseMarks[mark]"
        :title="t.pulseMarks[mark]"
        :disabled="!allows(pulse.note, mark)"
        @click="choose(withMark(s.hiHat.pulse, mark))"
      >
        {{ mark === "t" ? t.triplet : "." }}
      </button>
    </div>
  </Field>
  <div v-for="{ notes, name } in swings" :key="notes" class="swing">
    <Slider
      :value="s.swing[notes]"
      :min="s.limits.swingStraight"
      :max="s.limits.swingDotted"
      :caption="`${t.swing} ${name}`"
      :readout="`${Math.round(s.swing[notes] * 100)}%`"
      color="var(--hi-hat)"
      :note="moves(notes) ? null : t.swingIdle"
      @slide="(place) => swing(notes, place)"
    />
    <div class="presets">
      <button
        :disabled="at(notes, s.limits.swingStraight)"
        @click="swing(notes, s.limits.swingStraight)"
      >
        {{ t.swingReset }}
      </button>
      <button
        :class="{ chosen: at(notes, s.limits.swingTriplet) }"
        @click="swing(notes, s.limits.swingTriplet)"
      >
        {{ t.swing }}
      </button>
      <button
        :class="{ chosen: at(notes, s.limits.swingDotted) }"
        @click="swing(notes, s.limits.swingDotted)"
      >
        {{ t.shuffle }}
      </button>
    </div>
  </div>
  <Field :caption="t.accents">
    <ChoiceRow
      :columns="3"
      :options="accents"
      :value="s.hiHat.accents"
      :label="(a) => t.hiHatAccents[a]"
      @choose="(a) => send({ type: 'hiHatAccents', accents: a })"
    />
  </Field>
  <RandomFrame
    color="var(--hi-hat)"
    :random="s.hiHat.random"
    @step="(step) => send({ type: 'random', part: 'hiHat', step })"
  >
    <Slider
      :value="s.hiHat.density"
      :min="0"
      :max="100"
      :step="5"
      :caption="t.density"
      :readout="`${s.hiHat.density}%`"
      color="var(--hi-hat)"
      @change="(percent) => send({ type: 'density', percent })"
    />
  </RandomFrame>
</template>

<style scoped>
.pulse {
  display: flex;
  align-items: center;
  gap: 6px;
}

.pulse button {
  flex: 1;
  min-width: 0;
  padding: 0;
}

.pulse .mark {
  font-weight: 700;
}

.divider {
  align-self: stretch;
  width: 1px;
  margin: 4px 2px;
  background: var(--line);
}

.swing {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.presets {
  display: flex;
  gap: 6px;
}

.presets button {
  flex: 1;
  min-width: 0;
  min-height: 40px;
  padding: 0 4px;
}

</style>
