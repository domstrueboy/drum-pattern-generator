<script setup lang="ts">
// The kit: the drawing on the left (the photo's stand-in), then a row for
// each drum - its button, a load button for its own sound, and a fader
// with S and M, or for the crash where it plays. A drum's button or the
// drum itself opens its menu. Every menu opens under the rows, full width,
// so the kit, the buttons and the faders stay where they are. While
// playing, the drawing lights each drum as it's heard.
import { computed } from "vue";
import { DRUMS, INSTRUMENTS, color, label } from "../instruments";
import { crashLabel, useLabels } from "../labels";
import type { Instrument, Lit, SessionState } from "../session";
import { type Menu, useMenu } from "../useMenu";
import { useSession } from "../useSession";
import KitDrawing from "./KitDrawing.vue";
import KitErrorLine from "./KitErrorLine.vue";
import LevelFader from "./LevelFader.vue";
import MenuHost from "./MenuHost.vue";

defineProps<{ s: SessionState; lit: Lit | null }>();
const { send, pickSample } = useSession();
const { menu, open } = useMenu();
const t = useLabels();

/** The drum whose menu is open, if it's a drum's. */
const drum = computed(() =>
  (INSTRUMENTS as Menu[]).includes(menu.value as Menu) ? (menu.value as Instrument) : null,
);

/** A drum with notes set by hand outside its counts is marked, as an
 * edited preset is. */
function marked(s: SessionState, i: Instrument): string {
  const edited =
    i === "hiHat" ? s.hiHat.edited : i === "snare" ? s.snare.edited : i === "kick" && s.kick.edited;
  return edited ? " *" : "";
}

function pick(which: Instrument) {
  open(menu.value === which ? null : which);
}
</script>

<template>
  <div class="kit">
    <div class="drawing" role="group" :aria-label="t.kit">
      <KitDrawing :selected="drum" :lit="lit" @pick="pick" />
    </div>

    <button
      v-for="(i, row) in INSTRUMENTS"
      :key="i"
      class="name"
      :class="{ open: menu === i }"
      :style="{ color: color(i), borderColor: color(i), gridRow: row + 1 }"
      @click="pick(i)"
    >
      {{ label(t, i) }}{{ marked(s, i) }}
    </button>

    <button
      v-for="(i, row) in INSTRUMENTS"
      :key="`load-${i}`"
      class="square load"
      :style="{ color: color(i), gridRow: row + 1 }"
      :aria-label="`${t.loadFile}: ${label(t, i)}`"
      :title="`${t.loadFile}: ${label(t, i)}`"
      @click="pickSample(i, 'normal')"
    >
      <svg viewBox="0 0 20 20" width="20" height="20" aria-hidden="true">
        <path d="M10 3v10M6 9l4 4 4-4M4 15v2h12v-2" />
      </svg>
    </button>

    <div v-for="(i, row) in DRUMS" :key="i" class="mix" :style="{ gridRow: row + 1 }">
      <LevelFader
        :value="s.mixer[i].level"
        :color="color(i)"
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

    <!-- A file loaded from a drum's row says here why it wouldn't; the Sound menu says it itself. -->
    <KitErrorLine v-if="menu !== 'sound'" class="error" :error="s.kitError" />
    <MenuHost class="menu" :s="s" />
  </div>
</template>

<style scoped>
/*
 * Four fixed rows, one a drum, then a kit error, then the menu. The drum
 * buttons are as wide as the longest name ("Хай-хет"), the load buttons
 * 40 px, the faders keep 136 px (a 48 px fader, S and M); the drawing
 * takes what's left. On a 360 px phone its tap zones drop to about 34 px:
 * the drum buttons beside it open the same menus (the user, 2026-12-07).
 */
.kit {
  flex: 1;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto 40px minmax(136px, 1.2fr);
  grid-template-rows: repeat(4, 44px) auto auto;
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
  justify-self: stretch;
  padding: 0 6px;
  white-space: nowrap;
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

.load {
  grid-column: 3;
  display: grid;
  place-items: center;
}

.load svg {
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.mix {
  grid-column: 4;
  display: flex;
  align-items: center;
  gap: 4px;
  min-width: 0;
}

.mix :deep(.fader) {
  min-width: 48px;
}

.rule {
  grid-column: 4;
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

.error {
  grid-column: 1 / 5;
  grid-row: 5;
  margin-top: 6px;
}

.menu {
  grid-column: 1 / 5;
  grid-row: 6;
}
</style>
