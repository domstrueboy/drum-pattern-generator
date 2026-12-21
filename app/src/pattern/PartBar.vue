<script setup lang="ts">
// First, Edit - or, at the top of a sheet, ✕ to close it. Then the part
// buttons, Hi-hat to Metronome: a tap opens a part's sheet, a slide sets
// its level. Edit is one button, each press the next state (useNav's
// pressEdit): ✎ (off), 8, 16, off again; where notes sit between the 8ths,
// the offer to clear them shows in a line over the bar.
import { computed } from "vue";
import { noteColumns } from "../domain/notation/columns";
import { PARTS, type Part, color, fader, fill, markedLabel, soloMute } from "../domain/parts";
import { useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import { useSession, useSessionState } from "../stores/useSession";
import Icon from "../ui/Icon.vue";
import PartButton from "../ui/PartButton.vue";

/** `inSheet`: at the top of a sheet, which ✕ closes. */
defineProps<{ inSheet?: boolean }>();
const s = useSessionState();
const { send } = useSession();
const { nav, toggleSheet, closeSheet, pressEdit, answerClear } = useNav();
const t = useLabels();

function level(part: Part): number {
  if (part === "metronome") return s.value.mixer.metronome;
  return part === "crash" ? s.value.mixer.crash : s.value.mixer[part].level;
}

function setLevel(part: Part, position: number) {
  send({ type: "fader", fader: fader(part), position });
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
const fine = computed(() => columns.value.step === s.value.noteStep);
/** 8 or 16, with a t on the triplet grid: its 16ths' step is 2 ticks. */
const gridName = computed(
  () => `${fine.value ? 16 : 8}${s.value.noteStep === 2 ? t.triplet : ""}`,
);

function clearBetween() {
  send({ type: "clearSixteenths" });
  answerClear(true);
}
</script>

<template>
  <div class="part-bar">
    <div v-if="nav.edit.asking && !inSheet && columns.between > 0" class="ask" role="alert">
      <span class="question">{{ t.clearBetween(columns.between) }}</span>
      <button class="on" @click="clearBetween">{{ t.clear }}</button>
      <button class="square" :aria-label="t.cancel" :title="t.cancel" @click="answerClear(false)">
        ✕
      </button>
    </div>
    <div class="grid" role="group" :aria-label="t.parts">
      <button
        v-if="inSheet"
        class="tool"
        :aria-label="t.close"
        :title="t.close"
        @click="closeSheet"
      >
        ✕
      </button>
      <button
        v-else
        class="tool"
        :class="{ chosen: nav.edit.on }"
        :aria-pressed="nav.edit.on"
        :aria-label="nav.edit.on ? `${t.gridNotes}: ${gridName}` : t.edit"
        :title="nav.edit.on ? t.gridNotes : t.edit"
        @click="pressEdit(columns.between)"
      >
        <template v-if="nav.edit.on">{{ gridName }}</template>
        <Icon v-else name="edit" />
      </button>
      <PartButton
        v-for="part in PARTS"
        :key="part"
        :label="name(part)"
        :color="color(part)"
        v-bind="fill(part)"
        :level="level(part)"
        :selected="nav.sheet === part"
        :quiet="quiet(part)"
        @open="toggleSheet(part)"
        @level="(position) => setLevel(part, position)"
      >
        <Icon v-if="part === 'metronome'" name="metronome" />
      </PartButton>
    </div>
  </div>
</template>

<style scoped>
.part-bar {
  flex: none;
}

/* Edit and the five parts, as wide as each other. */
.grid {
  display: grid;
  grid-template-columns: repeat(6, minmax(0, 1fr));
  gap: 6px;
  padding: 8px 10px;
}

.tool {
  min-width: 0;
  min-height: 56px;
  padding: 0;
  font-size: 17px;
  border-radius: var(--round);
}

/* Round corners: a circle, as the part buttons are. */
:root[data-corners="circle"] .tool {
  justify-self: center;
  width: min(100%, 60px);
  min-height: 0;
  aspect-ratio: 1;
}

.ask {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 10px 0;
}

.question {
  flex: 1;
  font-size: 13px;
  line-height: 1.2;
}
</style>
