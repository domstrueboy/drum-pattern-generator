<script setup lang="ts">
// The app: why there's no sound, if there isn't; the screen, once an
// output has opened; the developer's readout on a desktop. Settings'
// theme, corners, language and rotation lock reach the page from here.
import { computed, watch, watchEffect } from "vue";
import { useTheme } from "./composables/useTheme";
import { ROTATIONS } from "./domain/session";
import { setLanguage } from "./labels";
import AppShell from "./shell/AppShell.vue";
import { useRefresh, useSession } from "./stores/useSession";

const { state } = useSession();
useRefresh();

// The session's part, once an output has opened: the guard for every
// component below, which read it themselves.
const s = computed(() => state.value?.session ?? null);

useTheme(() => s.value?.theme);

// Settings' corners: base.css squares --radius on `square`.
watchEffect(() => (document.documentElement.dataset.corners = s.value?.corners ?? "round"));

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
</script>

<template>
  <main>
    <p v-if="state?.error" class="error">{{ state.error }}</p>
    <AppShell v-if="s" class="shell" />
    <p v-if="state && !state.error" class="status">
      {{ state.device }} · {{ state.rate }} Hz ·
      {{ Math.round(state.latencyMs) }} ms · {{ state.xruns }} xruns
    </p>
  </main>
</template>

<style scoped>
/* The page itself never scrolls, or it would slide under the status bar. */
main {
  height: 100vh;
  display: flex;
  flex-direction: column;
  padding: var(--inset-top) var(--inset-right) var(--inset-bottom) var(--inset-left);
  box-sizing: border-box;
  overflow: hidden;
}

.shell {
  flex: 1;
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
