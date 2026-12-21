<script setup lang="ts">
// First, Edit's ✎ - while editing, a way out and the grid, 8 or 16 - or,
// at the top of a sheet, ✕ to close it. Then the part buttons, Hi-hat to
// Metronome: a tap opens a part's sheet, a slide sets its level. 16 can't
// go back to 8 while notes sit between the 8ths: it offers to clear them.
import { computed, ref, watch } from "vue";
import { noteColumns } from "../domain/notation/columns";
import { PARTS, type Part, color, fader, markedLabel, soloMute } from "../domain/parts";
import { useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import { useSession, useSessionState } from "../stores/useSession";
import PartButton from "../ui/PartButton.vue";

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
const fine = computed(() => columns.value.step === s.value.noteStep);
/** 8 or 16, with a t on the triplet grid: its 16ths' step is 2 ticks. */
const gridName = computed(
  () => `${fine.value ? 16 : 8}${s.value.noteStep === 2 ? t.triplet : ""}`,
);

/** Whether clearing the notes between the 8ths is offered. */
const asking = ref(false);
watch(
  () => nav.edit.on,
  () => (asking.value = false),
);

function gridPressed() {
  if (fine.value && columns.value.between > 0) asking.value = true;
  else toggleFine();
}

function clearBetween() {
  send({ type: "clearSixteenths" });
  if (nav.edit.fine) toggleFine();
  asking.value = false;
}
</script>

<template>
  <div class="part-bar">
    <div v-if="asking && !inSheet && columns.between > 0" class="ask" role="alert">
      <span class="question">{{ t.clearBetween(columns.between) }}</span>
      <button class="on" @click="clearBetween">{{ t.clear }}</button>
      <button class="square" :aria-label="t.cancel" :title="t.cancel" @click="asking = false">
        ✕
      </button>
    </div>
    <div
      class="buttons"
      :class="{ crowded: nav.edit.on && !inSheet }"
      role="group"
      :aria-label="t.parts"
    >
      <button
        v-if="inSheet"
        class="tool"
        :aria-label="t.close"
        :title="t.close"
        @click="closeSheet"
      >
        ✕
      </button>
      <template v-else-if="nav.edit.on">
        <button class="tool" :aria-label="t.editDone" :title="t.editDone" @click="toggleEdit">
          ✕
        </button>
        <button class="tool" :aria-label="t.gridNotes" :title="t.gridNotes" @click="gridPressed">
          {{ gridName }}
        </button>
      </template>
      <button v-else class="tool" :aria-label="t.edit" :title="t.edit" @click="toggleEdit">
        <svg class="icon" viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
          <path d="M4 20l1-5L16 4l4 4L9 19z" />
          <path d="M13 7l4 4" />
        </svg>
      </button>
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
    </div>
  </div>
</template>

<style scoped>
.part-bar {
  flex: none;
}

.buttons {
  display: flex;
  gap: 6px;
  padding: 8px 10px;
}

/* Seven buttons while editing: closer, the names smaller, so Малый fits. */
.crowded {
  gap: 4px;
  padding: 8px;
  --part-font: 12px;
}

/* ✎, ✕ or the grid: sized as a part button, at the bar's left end. */
.tool {
  flex: 1;
  min-width: 0;
  min-height: 56px;
  padding: 0;
  font-size: 17px;
}

.ask {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 10px 0;
}

.question {
  flex: 1;
  font-size: 14px;
}

.icon {
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
