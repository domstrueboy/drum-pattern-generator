<script setup lang="ts">
// Pattern: Bars, the notation, and the part buttons under it. With the
// notation in one line, the kit drawing takes the room left - lit as each
// drum is heard, and a tap on a drum opens its sheet; stacked, the
// notation takes it all.
import { computed } from "vue";
import { INSTRUMENTS } from "../domain/parts";
import type { Playhead } from "../domain/session";
import { useLabels } from "../labels";
import BarsRow from "../pattern/BarsRow.vue";
import KitDrawing from "../pattern/KitDrawing.vue";
import NotationView from "../pattern/NotationView.vue";
import PartBar from "../pattern/PartBar.vue";
import { useNav } from "../stores/useNav";
import { useSessionState } from "../stores/useSession";

defineProps<{ playhead: Playhead | null }>();
const s = useSessionState();
const { nav, toggleSheet } = useNav();
const t = useLabels();

/** The drum whose sheet is open, if it's a drum's. */
const open = computed(() => INSTRUMENTS.find((i) => i === nav.sheet) ?? null);
</script>

<template>
  <div class="pattern">
    <BarsRow />
    <NotationView class="notation" :class="s.view" :playhead="playhead" />
    <div v-if="s.view === 'scrolled'" class="kit">
      <div class="frame" role="group" :aria-label="t.kit">
        <KitDrawing :selected="open" :lit="playhead?.lit ?? null" @pick="toggleSheet" />
      </div>
    </div>
    <PartBar />
  </div>
</template>

<style scoped>
.pattern {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}

.notation {
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
}

/* In one line the notation is a bar high; the kit takes the rest. */
.notation.scrolled {
  flex: none;
}

.kit {
  flex: 1;
  min-height: 0;
  display: flex;
  justify-content: center;
  padding: 8px;
}

/* A dark frame, like a photo's: the bright drum colours in any theme. */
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
