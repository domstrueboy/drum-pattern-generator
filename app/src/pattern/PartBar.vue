<script setup lang="ts">
// The part buttons, Hi-hat to Metronome: a tap opens a part's sheet, a
// slide sets its level. Last, Edit's ✎ - while editing, the 16ths and a
// way out - or, at the top of a sheet, ✕ to close it.
import { computed } from "vue";
import { noteColumns } from "../domain/notation/columns";
import { PARTS, type Part, color, fader, markedLabel, soloMute } from "../domain/parts";
import { useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import { useSession, useSessionState } from "../stores/useSession";
import PartButton from "../ui/PartButton.vue";
import ToggleButton from "../ui/ToggleButton.vue";

/** `inSheet`: at the top of a sheet, which ✕ closes. */
defineProps<{ inSheet?: boolean }>();
const s = useSessionState();
const { send } = useSession();
const { nav, toggleSheet, closeSheet, toggleEdit, toggleFine } = useNav();
const t = useLabels();

function level(part: Part): number | null {
  if (part === "crash") return null;
  return part === "metronome" ? s.value.mixer.metronome : s.value.mixer[part].level;
}

function setLevel(part: Part, position: number) {
  const which = fader(part);
  if (which) send({ type: "fader", fader: which, position });
}

/** Not heard now: the metronome off, the drums off, or this one muted. */
function quiet(part: Part): boolean {
  if (part === "metronome") return !s.value.metronome;
  return !s.value.mixer.drumsOn || (soloMute(part) && s.value.mixer[part].mute);
}

function name(part: Part): string {
  return part === "metronome" ? t.metronome : markedLabel(t, s.value, part);
}

const columns = computed(() => noteColumns(s.value, nav.edit));
/** 16ths, or 16th triplets on the triplet grid: its step is 2 ticks. */
const fineName = computed(() => `16${s.value.noteStep === 2 ? t.triplet : ""}`);
</script>

<template>
  <div class="part-bar" role="group" :aria-label="t.parts">
    <PartButton
      v-for="part in PARTS"
      :key="part"
      :label="name(part)"
      :color="color(part)"
      :level="level(part)"
      :selected="nav.sheet === part"
      :quiet="quiet(part)"
      @open="toggleSheet(part)"
      @level="(position) => setLevel(part, position)"
    >
      <svg
        v-if="part === 'metronome'"
        class="icon"
        viewBox="0 0 24 24"
        width="22"
        height="22"
        aria-hidden="true"
      >
        <path d="M8 21h8l-3-17h-2z" />
        <path d="M12 15l5-8" />
      </svg>
    </PartButton>

    <button v-if="inSheet" class="end" :aria-label="t.close" :title="t.close" @click="closeSheet">
      ✕
    </button>
    <template v-else-if="nav.edit.on">
      <ToggleButton
        class="end"
        :on="columns.step === s.noteStep"
        tone="chosen"
        :disabled="columns.needed"
        :aria-label="t.fineGrid"
        :title="t.fineGrid"
        @toggle="toggleFine"
      >
        {{ fineName }}
      </ToggleButton>
      <button class="end" :aria-label="t.editDone" :title="t.editDone" @click="toggleEdit">
        ✕
      </button>
    </template>
    <button v-else class="end" :aria-label="t.edit" :title="t.edit" @click="toggleEdit">✎</button>
  </div>
</template>

<style scoped>
.part-bar {
  flex: none;
  display: flex;
  gap: 6px;
  padding: 8px 10px;
}

.end {
  flex: none;
  width: 44px;
  min-height: 44px;
  padding: 0;
  font-size: 18px;
}

.icon {
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
