<script setup lang="ts">
// The sheet open, whichever it is. A part's has the part buttons on top -
// another part a tap away - then, for a drum, its sound: files, solo,
// mute. Bar skip's has its name, and so has a part's on its side, where
// the part buttons are beside it already.
import { computed } from "vue";
import { useLandscape } from "../composables/useLandscape";
import { INSTRUMENTS, color, label } from "../domain/parts";
import { useLabels } from "../labels";
import PartBar from "../pattern/PartBar.vue";
import BarSkipSheet from "../sheets/BarSkipSheet.vue";
import CrashSheet from "../sheets/CrashSheet.vue";
import HiHatSheet from "../sheets/HiHatSheet.vue";
import KickSheet from "../sheets/KickSheet.vue";
import KitErrorLine from "../sheets/KitErrorLine.vue";
import MetronomeSheet from "../sheets/MetronomeSheet.vue";
import SnareSheet from "../sheets/SnareSheet.vue";
import SoundRow from "../sheets/SoundRow.vue";
import { useNav } from "../stores/useNav";
import { useSessionState } from "../stores/useSession";
import Sheet from "./Sheet.vue";

const s = useSessionState();
const { nav, closeSheet } = useNav();
const t = useLabels();

const SHEETS = {
  hiHat: HiHatSheet,
  snare: SnareSheet,
  kick: KickSheet,
  crash: CrashSheet,
  metronome: MetronomeSheet,
  barSkip: BarSkipSheet,
};

/** The drum whose sheet is open, if it's a drum's. */
const instrument = computed(() => INSTRUMENTS.find((i) => i === nav.sheet) ?? null);
const part = computed(() => (nav.sheet === "barSkip" ? null : nav.sheet));
const landscape = useLandscape();
</script>

<template>
  <Sheet
    v-if="nav.sheet"
    :key="nav.sheet"
    :color="part ? color(part) : 'var(--muted)'"
    :label="part ? label(t, part) : t.barSkip"
    :pull="!landscape"
    @close="closeSheet"
  >
    <template #header>
      <PartBar v-if="part && !landscape" in-sheet />
      <div v-else class="title">
        <h2 :style="part ? { color: color(part) } : undefined">
          {{ part ? label(t, part) : t.barSkip }}
        </h2>
        <button class="close" :aria-label="t.close" :title="t.close" @click="closeSheet">✕</button>
      </div>
    </template>
    <template v-if="instrument">
      <SoundRow :instrument="instrument" />
      <KitErrorLine :error="s.kitError" />
    </template>
    <component :is="SHEETS[nav.sheet]" />
  </Sheet>
</template>

<style scoped>
.title {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 4px 10px 8px 12px;
}

h2 {
  margin: 0;
  font-size: 17px;
  font-weight: 700;
}

.close {
  width: 44px;
  min-height: 44px;
  padding: 0;
  font-size: 18px;
}
</style>
