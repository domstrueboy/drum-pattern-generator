<script setup lang="ts">
// The kit: the whole kit drawn on the left (the photo's stand-in), its
// hi-hat, snare, kick and crash the buttons for their menus; on the
// right a fader with S and M for each drum, named in its colour. A drum's
// menu opens over the faders, so the kit stays in view and another drum
// is one tap away; Bar skip's and Sound's cover the whole kit.
import { computed, nextTick, ref, watch } from "vue";
import { useLabels } from "../labels";
import type { DrumInstrument, SessionState } from "../session";
import { type Menu, useMenu } from "../useMenu";
import { useSession } from "../useSession";
import BarSkipMenu from "./BarSkipMenu.vue";
import CrashMenu from "./CrashMenu.vue";
import HiHatMenu from "./HiHatMenu.vue";
import KickMenu from "./KickMenu.vue";
import KitDrawing from "./KitDrawing.vue";
import LevelFader from "./LevelFader.vue";
import SnareMenu from "./SnareMenu.vue";
import SoundMenu from "./SoundMenu.vue";

defineProps<{ s: SessionState }>();
const { send } = useSession();
const { menu, open } = useMenu();
const t = useLabels();
const instruments: DrumInstrument[] = ["hiHat", "snare", "kick"];
const colors: Record<DrumInstrument, string> = {
  hiHat: "var(--hi-hat)",
  snare: "var(--snare)",
  kick: "var(--kick)",
};

type Drum = DrumInstrument | "crash";
const drums: readonly Menu[] = ["hiHat", "snare", "kick", "crash"];

/** The drum whose menu is open, if it's a drum's. */
const drum = computed(() =>
  menu.value && drums.includes(menu.value) ? (menu.value as Drum) : null,
);

// A tall menu may run below the screen: bring it into view, or the press
// seems to do nothing.
const panel = ref<HTMLElement | null>(null);
watch(menu, async (which) => {
  if (!which) return;
  await nextTick();
  panel.value?.scrollIntoView({ block: "nearest", behavior: "smooth" });
});

function pick(which: Drum) {
  open(menu.value === which ? null : which);
}
</script>

<template>
  <div class="kit">
    <div v-if="!menu || drum" class="drawing" role="group" :aria-label="t.kit">
      <KitDrawing :selected="drum" @pick="pick" />
    </div>

    <div v-if="!menu" class="mixer">
      <div v-for="i in instruments" :key="i" class="channel">
        <span class="name" :style="{ color: colors[i] }">{{ t.instruments[i] }}</span>
        <div class="controls">
          <LevelFader
            :value="s.mixer[i].level"
            :color="colors[i]"
            :label="t.instruments[i]"
            @change="(position) => send({ type: 'fader', fader: i, position })"
          />
          <button
            class="square"
            :class="{ on: s.mixer[i].solo }"
            :aria-label="t.solo"
            :title="t.solo"
            @click="send({ type: 'solo', instrument: i })"
          >
            S
          </button>
          <button
            class="square"
            :class="{ muted: s.mixer[i].mute }"
            :aria-label="t.mute"
            :title="t.mute"
            @click="send({ type: 'mute', instrument: i })"
          >
            M
          </button>
        </div>
      </div>
    </div>

    <div v-else ref="panel" class="menu" :class="{ whole: !drum }">
      <HiHatMenu v-if="menu === 'hiHat'" :s="s" />
      <SnareMenu v-else-if="menu === 'snare'" :s="s" />
      <KickMenu v-else-if="menu === 'kick'" :s="s" />
      <CrashMenu v-else-if="menu === 'crash'" :s="s" />
      <BarSkipMenu v-else-if="menu === 'barSkip'" :s="s" />
      <SoundMenu v-else :s="s" />
    </div>
  </div>
</template>

<style scoped>
/*
 * The drawing never narrower than 184 px, so each drum's tap zone stays
 * 40 px across; the faders take the rest.
 */
.kit {
  flex: 1;
  display: grid;
  grid-template-columns: minmax(184px, 1.1fr) minmax(0, 1fr);
  column-gap: 8px;
  align-items: start;
  padding: 6px 8px;
  background: rgba(0, 0, 0, 0.3);
}

.drawing {
  grid-column: 1;
  grid-row: 1;
  overflow: hidden;
  border-radius: 8px;
  background:
    radial-gradient(transparent 40%, rgba(0, 0, 0, 0.5) 100%),
    linear-gradient(160deg, rgb(30, 34, 48), rgb(12, 14, 22));
}

.mixer {
  grid-column: 2;
  grid-row: 1;
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.name {
  font-size: 12px;
  font-weight: 600;
  line-height: 14px;
}

.controls {
  display: flex;
  align-items: center;
  gap: 4px;
}

.muted {
  background: var(--stop);
  color: white;
}

.menu {
  grid-column: 2;
  grid-row: 1;
  min-width: 0;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.04);
}

.menu.whole {
  grid-column: 1 / 3;
}
</style>
