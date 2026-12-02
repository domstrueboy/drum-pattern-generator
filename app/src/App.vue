<script setup lang="ts">
// The one screen. Portrait: top to bottom as the spec lists it.
// Landscape: the notation and the kit on the left, the other controls on
// the right.
import { computed, watch, watchEffect } from "vue";
import BarsRow from "./components/BarsRow.vue";
import KitPanel from "./components/KitPanel.vue";
import MetronomeRow from "./components/MetronomeRow.vue";
import NotationView from "./components/NotationView.vue";
import TransportRow from "./components/TransportRow.vue";
import { setLanguage } from "./labels";
import { LOOKS } from "./look";
import { ROTATIONS, type SessionState } from "./session";
import { usePlayhead, useRefresh, useSession } from "./useSession";

const { state } = useSession();
useRefresh();

// The session's part, once an output has opened.
const s = computed(() =>
  state.value?.bpm !== undefined ? (state.value as SessionState) : null,
);

// Settings' theme: its colours, and dark ink on a light one.
watchEffect(() => {
  const look = LOOKS[s.value?.theme ?? "black"];
  const root = document.documentElement;
  root.style.setProperty("--bg", look.from);
  root.style.setProperty("--bg-to", look.to);
  root.dataset.theme = look.light ? "light" : "dark";
});

// Settings' language, every label at once.
watchEffect(() => setLanguage(s.value?.language ?? "phone"));

// The padlock's hold on the screen, the last launch's from the start.
watch(
  () => s.value?.rotationLock,
  (lock) => {
    if (lock === undefined) return;
    window.DpgOrientation?.hold(lock === null ? -1 : ROTATIONS.indexOf(lock));
  },
);

// One playhead for the notation's line, the kit's lights and Tap
// tempo's blink.
const playhead = usePlayhead(() => s.value?.playing ?? false);
</script>

<template>
  <main>
    <p v-if="state?.error" class="error">{{ state.error }}</p>
    <div v-if="s" class="screen">
      <div class="area-controls">
        <BarsRow :s="s" />
        <MetronomeRow :s="s" />
        <TransportRow :s="s" :blink="playhead?.blink ?? 0" />
      </div>
      <NotationView class="area-notation" :s="s" :playhead="playhead" />
      <KitPanel class="area-kit" :s="s" :lit="playhead?.lit ?? null" />
    </div>
    <p v-if="state && !state.error" class="status">
      {{ state.device }} · {{ state.rate }} Hz ·
      {{ Math.round(state.latencyMs) }} ms · {{ state.xruns }} xruns
    </p>
  </main>
</template>

<style>
/*
 * Dark ink on light, or light on dark, as the theme asks; --bg and
 * --bg-to are Settings' theme, set from App's script. The drums' colours
 * on the kit drawing's dark frame are the --kit-* ones, in either theme.
 */
:root {
  --kit-hi-hat: rgb(34, 211, 238);
  --kit-snare: rgb(226, 232, 240);
  --kit-kick: rgb(251, 146, 60);
  --kit-crash: rgb(250, 204, 21);
  --bg: rgb(4, 5, 11);
  --text: rgb(203, 213, 225);
  /* See-through, so it keeps its contrast on any background. */
  --muted: rgba(203, 213, 225, 0.55);
  --button: rgba(30, 41, 59, 0.6);
  --selected: rgb(203, 213, 225);
  --on-selected: rgb(4, 5, 11);
  --on: rgb(245, 158, 11);
  --on-ink: rgb(4, 5, 11);
  --start: rgb(22, 163, 74);
  --stop: rgb(185, 28, 28);
  --drums: rgb(148, 163, 184);
  --hi-hat: var(--kit-hi-hat);
  --snare: var(--kit-snare);
  --kick: var(--kit-kick);
  --crash: var(--kit-crash);
  --row: rgba(255, 255, 255, 0.03);
  --line: rgba(255, 255, 255, 0.08);
  --line-soft: rgba(255, 255, 255, 0.06);
  --sunk: rgba(0, 0, 0, 0.3);
  --sunk-deep: rgba(0, 0, 0, 0.35);
  --raised: rgba(255, 255, 255, 0.04);
  --open: rgba(255, 255, 255, 0.12);
  font-family: system-ui, sans-serif;
  color: var(--text);
  background: var(--bg);
}

:root[data-theme="light"] {
  --text: rgb(30, 41, 59);
  --muted: rgba(30, 41, 59, 0.65);
  --button: rgba(255, 255, 255, 0.6);
  --selected: rgb(30, 41, 59);
  --on-selected: rgb(248, 250, 252);
  --drums: rgb(100, 116, 139);
  --hi-hat: rgb(8, 145, 178);
  --snare: rgb(51, 65, 85);
  --kick: rgb(234, 88, 12);
  --crash: rgb(202, 138, 4);
  --row: rgba(255, 255, 255, 0.25);
  --line: rgba(0, 0, 0, 0.1);
  --line-soft: rgba(0, 0, 0, 0.07);
  --sunk: rgba(255, 255, 255, 0.3);
  --sunk-deep: rgba(255, 255, 255, 0.4);
  --raised: rgba(255, 255, 255, 0.4);
  --open: rgba(0, 0, 0, 0.08);
}

body {
  margin: 0;
  background: linear-gradient(160deg, var(--bg), var(--bg-to, var(--bg))) fixed;
  user-select: none;
  -webkit-tap-highlight-color: transparent;
}

main {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  padding: env(safe-area-inset-top) env(safe-area-inset-right)
    env(safe-area-inset-bottom) env(safe-area-inset-left);
  box-sizing: border-box;
}

button {
  min-width: 40px;
  min-height: 40px;
  padding: 0 12px;
  border: none;
  border-radius: 6px;
  background: var(--button);
  color: var(--text);
  font: inherit;
  font-size: 15px;
}

button.selected {
  background: var(--selected);
  color: var(--on-selected);
}

button.on {
  background: var(--on);
  color: var(--on-ink);
}

.row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  padding: 6px 8px;
  background: var(--row);
  border-bottom: 1px solid var(--line);
}

.group {
  display: flex;
  align-items: center;
  gap: 4px;
}

.square {
  width: 40px;
  padding: 0;
}

.wide {
  min-width: 104px;
}

.caption {
  font-size: 12px;
  color: var(--muted);
}

.screen {
  flex: 1;
  display: flex;
  flex-direction: column;
}

/*
 * On its side a phone is too short for the rows one under another: the
 * notation and the kit share the left half, the other rows the right.
 * The notation takes what height is left, but never less than one bar's
 * worth: a tall menu scrolls inside the kit instead. The page itself never
 * scrolls, or it would slide under the status bar.
 */
@media (orientation: landscape) and (min-width: 600px) {
  main {
    height: 100vh;
    overflow: hidden;
  }

  .screen {
    min-height: 0;
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    grid-template-rows: minmax(170px, 1fr) minmax(0, auto);
    grid-template-areas:
      "notation controls"
      "kit controls";
  }

  .area-controls {
    grid-area: controls;
    min-height: 0;
    overflow-y: auto;
  }

  .area-controls .row {
    padding: 4px 8px;
  }

  .area-notation {
    grid-area: notation;
    min-height: 0;
    overflow-y: auto;
  }

  .area-notation,
  .area-kit {
    border-right: 1px solid var(--line);
  }

  .area-kit {
    grid-area: kit;
    min-height: 0;
    overflow-y: auto;
  }

  /* The developer's readout: no room for it on its side. */
  .status {
    display: none;
  }
}

/* The developer's readout: on a phone it costs a row the screen lacks. */
@media (pointer: coarse) {
  .status {
    display: none;
  }
}

.status {
  margin: 2px 8px;
  font-size: 11px;
  color: var(--muted);
}

.error {
  margin: 0;
  padding: 8px;
  background: rgb(127, 29, 29);
  color: white;
}
</style>
