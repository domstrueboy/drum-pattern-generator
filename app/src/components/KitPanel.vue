<script setup lang="ts">
// The kit: the drawing on the left (the photo's stand-in), then a row for
// each drum - its button, and a fader with S and M, or for the crash
// where it plays. A drum's button or the drum itself opens its menu. Every
// menu opens under the rows, full width, so the kit, the buttons and the
// faders stay where they are. While playing, the drawing lights each
// drum as it's heard.
import { computed, nextTick, ref, watch } from "vue";
import { crashLabel, useLabels } from "../labels";
import type { DrumInstrument, Lit, SessionState } from "../session";
import { type Menu, useMenu } from "../useMenu";
import { useSession } from "../useSession";
import BarSkipMenu from "./BarSkipMenu.vue";
import CrashMenu from "./CrashMenu.vue";
import GroovesMenu from "./GroovesMenu.vue";
import HiHatMenu from "./HiHatMenu.vue";
import KickMenu from "./KickMenu.vue";
import KitDrawing from "./KitDrawing.vue";
import LevelFader from "./LevelFader.vue";
import SettingsMenu from "./SettingsMenu.vue";
import SnareMenu from "./SnareMenu.vue";
import SoundMenu from "./SoundMenu.vue";

defineProps<{ s: SessionState; lit: Lit | null }>();
const { send } = useSession();
const { menu, open } = useMenu();
const t = useLabels();

type Drum = DrumInstrument | "crash";
const instruments: DrumInstrument[] = ["hiHat", "snare", "kick"];
const drums: Drum[] = [...instruments, "crash"];
const colors: Record<Drum, string> = {
  hiHat: "var(--hi-hat)",
  snare: "var(--snare)",
  kick: "var(--kick)",
  crash: "var(--crash)",
};

/** The drum whose menu is open, if it's a drum's. */
const drum = computed(() =>
  (drums as Menu[]).includes(menu.value as Menu) ? (menu.value as Drum) : null,
);

// The menu opens below the rows, maybe below the screen: bring it into
// view, or the press seems to do nothing.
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
    <div class="drawing" role="group" :aria-label="t.kit">
      <KitDrawing :selected="drum" :lit="lit" @pick="pick" />
    </div>

    <button
      v-for="(i, row) in drums"
      :key="i"
      class="name"
      :class="{ open: menu === i }"
      :style="{ color: colors[i], borderColor: colors[i], gridRow: row + 1 }"
      @click="pick(i)"
    >
      {{ i === "crash" ? t.crash : t.instruments[i] }}
    </button>

    <div v-for="(i, row) in instruments" :key="i" class="mix" :style="{ gridRow: row + 1 }">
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
    <span class="rule">{{ crashLabel(s.crash) }}</span>

    <div v-if="menu" ref="panel" class="menu">
      <HiHatMenu v-if="menu === 'hiHat'" :s="s" />
      <SnareMenu v-else-if="menu === 'snare'" :s="s" />
      <KickMenu v-else-if="menu === 'kick'" :s="s" />
      <CrashMenu v-else-if="menu === 'crash'" :s="s" />
      <BarSkipMenu v-else-if="menu === 'barSkip'" :s="s" />
      <GroovesMenu v-else-if="menu === 'grooves'" :s="s" />
      <SettingsMenu v-else-if="menu === 'settings'" :s="s" />
      <SoundMenu v-else :s="s" />
    </div>
  </div>
</template>

<style scoped>
/*
 * Four fixed rows, one a drum, and the menu under them. The faders keep
 * 136 px (a 48 px fader, S and M); the drawing takes what's left, which
 * on a 360 px phone still leaves each drum's tap zone 40 px across.
 */
.kit {
  flex: 1;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 76px minmax(136px, 1.2fr);
  grid-template-rows: repeat(4, 44px) auto;
  align-content: start;
  column-gap: 8px;
  align-items: center;
  padding: 6px 8px;
  background: var(--sunk);
}

.drawing {
  grid-column: 1;
  grid-row: 1 / 5;
  align-self: stretch;
  overflow: hidden;
  /* A dark frame, like a photo's: the bright drum colours in any theme. */
  --hi-hat: var(--kit-hi-hat);
  --snare: var(--kit-snare);
  --kick: var(--kit-kick);
  --crash: var(--kit-crash);
  border-radius: 8px;
  background:
    radial-gradient(transparent 40%, rgba(0, 0, 0, 0.5) 100%),
    linear-gradient(160deg, rgb(30, 34, 48), rgb(12, 14, 22));
}

.name {
  grid-column: 2;
  width: 76px;
  padding: 0 6px;
  text-align: left;
  font-size: 13px;
  font-weight: 600;
  border: 1px solid;
  background: var(--button);
}

.name.open {
  background: var(--open);
  box-shadow: inset 4px 0 0 currentColor;
}

.mix {
  grid-column: 3;
  display: flex;
  align-items: center;
  gap: 4px;
  min-width: 0;
}

.mix :deep(.fader) {
  min-width: 48px;
}

.rule {
  grid-column: 3;
  grid-row: 4;
  font-size: 13px;
  color: var(--muted);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.muted {
  background: var(--stop);
  color: white;
}

.menu {
  grid-column: 1 / 4;
  grid-row: 5;
  min-width: 0;
  margin-top: 8px;
  border-radius: 8px;
  background: var(--raised);
}
</style>
