<script setup lang="ts">
// Right under the notation: Notes, which lays the grid over it, and once
// on, 16, which gives an 8ths groove 16ths to tap one in. A groove with
// 16ths has them anyway: 16 stays on.
import { computed } from "vue";
import { useLabels } from "../labels";
import type { SessionState } from "../session";
import { noteColumns, useNotes } from "../useNotes";

const props = defineProps<{ s: SessionState }>();
const { open, fine } = useNotes();
const t = useLabels();

const columns = computed(() => noteColumns(props.s));
/** 16ths, or 16th triplets on the triplet grid: its step is 2 ticks. */
const fineName = computed(() => `16${props.s.noteStep === 2 ? t.triplet : ""}`);
</script>

<template>
  <div class="notes-bar">
    <button class="wide" :class="{ selected: open }" @click="open = !open">✎ {{ t.notes }}</button>
    <button
      v-if="open"
      class="square"
      :class="{ selected: columns.step === s.noteStep }"
      :disabled="columns.needed"
      :aria-label="t.fineGrid"
      :title="t.fineGrid"
      @click="fine = !fine"
    >
      {{ fineName }}
    </button>
  </div>
</template>

<style scoped>
.notes-bar {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 8px;
  background: var(--sunk-deep);
  border-top: 1px solid var(--line-soft);
}
</style>
