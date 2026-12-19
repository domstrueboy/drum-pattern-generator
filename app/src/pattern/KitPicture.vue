<script setup lang="ts">
// The kit drawing in its dark frame, like a photo's: the bright drum
// colours in any theme. Lit as each drum is heard; a tap on a drum opens
// its sheet, the drum marked while it's open.
import { computed } from "vue";
import { INSTRUMENTS } from "../domain/parts";
import type { Playhead } from "../domain/session";
import { useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import KitDrawing from "./KitDrawing.vue";

defineProps<{ playhead: Playhead | null }>();
const { nav, toggleSheet } = useNav();
const t = useLabels();

/** The drum whose sheet is open, if it's a drum's. */
const open = computed(() => INSTRUMENTS.find((i) => i === nav.sheet) ?? null);
</script>

<template>
  <div class="kit">
    <div class="frame" role="group" :aria-label="t.kit">
      <KitDrawing :selected="open" :lit="playhead?.lit ?? null" @pick="toggleSheet" />
    </div>
  </div>
</template>

<style scoped>
.kit {
  flex: 1;
  min-height: 0;
  display: flex;
  justify-content: center;
  padding: 8px;
}

.frame {
  height: 100%;
  max-width: 100%;
  aspect-ratio: 160 / 176;
  overflow: hidden;
  --hi-hat: var(--kit-hi-hat);
  --snare: var(--kit-snare);
  --kick: var(--kit-kick);
  --crash: var(--kit-crash);
  border-radius: 8px;
  background:
    radial-gradient(transparent 40%, rgba(0, 0, 0, 0.5) 100%),
    linear-gradient(160deg, rgb(30, 34, 48), rgb(12, 14, 22));
}
</style>
