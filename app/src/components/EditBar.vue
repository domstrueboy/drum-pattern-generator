<script setup lang="ts">
// Right under the notation: Edit, which lays the grid over it, and once
// on, 16, which gives an 8ths groove 16ths to tap one in. A groove with
// 16ths has them anyway: 16 stays on.
import { computed } from "vue";
import { noteColumns } from "../domain/notation/columns";
import { useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import { useSessionState } from "../stores/useSession";
import ToggleButton from "../ui/ToggleButton.vue";

const s = useSessionState();
const { nav, toggleEdit, toggleFine } = useNav();
const t = useLabels();

const columns = computed(() => noteColumns(s.value, nav.edit));
/** 16ths, or 16th triplets on the triplet grid: its step is 2 ticks. */
const fineName = computed(() => `16${s.value.noteStep === 2 ? t.triplet : ""}`);
</script>

<template>
  <div class="edit-bar">
    <ToggleButton class="wide" :on="nav.edit.on" tone="chosen" @toggle="toggleEdit">
      ✎ {{ t.edit }}
    </ToggleButton>
    <ToggleButton
      v-if="nav.edit.on"
      class="square"
      :on="columns.step === s.noteStep"
      tone="chosen"
      :disabled="columns.needed"
      :aria-label="t.fineGrid"
      :title="t.fineGrid"
      @toggle="toggleFine"
    >
      {{ fineName }}
    </ToggleButton>
  </div>
</template>

<style scoped>
.edit-bar {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 8px;
  background: var(--sunk-deep);
  border-top: 1px solid var(--line-soft);
}
</style>
