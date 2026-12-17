<script setup lang="ts">
// The one screen. Portrait: top to bottom as the spec lists it.
// Landscape: the notation and the kit on the left, the other controls on
// the right. The Notes grid, open, comes right under the notation.
import { computed, watch, watchEffect } from "vue";
import BarsRow from "./components/BarsRow.vue";
import KitPanel from "./components/KitPanel.vue";
import MetronomeRow from "./components/MetronomeRow.vue";
import NotationView from "./components/NotationView.vue";
import NotesGrid from "./components/NotesGrid.vue";
import TransportRow from "./components/TransportRow.vue";
import { setLanguage } from "./labels";
import { LOOKS } from "./look";
import { ROTATIONS } from "./session";
import { useNotes } from "./useNotes";
import { usePlayhead, useRefresh, useSession } from "./useSession";

const { state } = useSession();
const { open: notesOpen } = useNotes();
useRefresh();

// The session's part, once an output has opened.
const s = computed(() => state.value?.session ?? null);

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
      <NotesGrid v-if="notesOpen" class="area-notes" :s="s" />
      <KitPanel class="area-kit" :s="s" :lit="playhead?.lit ?? null" />
    </div>
    <p v-if="state && !state.error" class="status">
      {{ state.device }} · {{ state.rate }} Hz ·
      {{ Math.round(state.latencyMs) }} ms · {{ state.xruns }} xruns
    </p>
  </main>
</template>

<style scoped>
main {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  padding: var(--inset-top) var(--inset-right) var(--inset-bottom) var(--inset-left);
  box-sizing: border-box;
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
    grid-template-rows: minmax(170px, 1fr) auto minmax(0, auto);
    grid-template-areas:
      "notation controls"
      "notes controls"
      "kit controls";
  }

  .area-controls {
    grid-area: controls;
    min-height: 0;
    overflow-y: auto;
  }

  .area-controls :deep(.row) {
    padding: 4px 8px;
  }

  .area-notation {
    grid-area: notation;
    min-height: 0;
    overflow-y: auto;
  }

  .area-notes {
    grid-area: notes;
  }

  .area-notation,
  .area-notes,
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
  background: var(--error);
  color: white;
}
</style>
