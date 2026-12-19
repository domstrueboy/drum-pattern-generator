<script setup lang="ts">
// Where everything goes. Upright: the screen the tab bar shows, a sheet
// risen over it while one is open (the tab bar stepping aside), and the
// dashboard always at the bottom. On its side: Pattern on the left, and
// on the right the sheet, the other screen or the kit drawing, then the
// dashboard and the tabs. The only place that knows which way up the screen is.
import { computed } from "vue";
import { useBackButton } from "../composables/useBackButton";
import { useLandscape } from "../composables/useLandscape";
import { usePlayhead } from "../composables/usePlayhead";
import GroovesScreen from "../screens/GroovesScreen.vue";
import KitPicture from "../pattern/KitPicture.vue";
import PatternScreen from "../screens/PatternScreen.vue";
import SettingsScreen from "../screens/SettingsScreen.vue";
import SoundScreen from "../screens/SoundScreen.vue";
import { useNav } from "../stores/useNav";
import { useSessionState } from "../stores/useSession";
import Dashboard from "./Dashboard.vue";
import SheetHost from "./SheetHost.vue";
import TabBar from "./TabBar.vue";

const s = useSessionState();
const { nav, closeSheet, back } = useNav();
useBackButton(back);
const landscape = useLandscape();

// One playhead for the notation's line, the kit's lights and Tap tempo's
// blink.
const playhead = usePlayhead(() => s.value.playing);

const SCREENS = { sound: SoundScreen, grooves: GroovesScreen, settings: SettingsScreen };
/** The screen other than Pattern showing, if one is. */
const other = computed(() => (nav.tab === "pattern" ? null : SCREENS[nav.tab]));
</script>

<template>
  <div class="shell" :class="{ landscape }">
    <div class="stage">
      <PatternScreen v-if="landscape || !other" :playhead="playhead" :fit="landscape" />
      <div v-else class="screen">
        <component :is="other" />
      </div>
      <template v-if="!landscape">
        <Transition name="fade">
          <div v-if="nav.sheet" class="scrim" @click="closeSheet"></div>
        </Transition>
        <Transition name="rise">
          <SheetHost v-if="nav.sheet" class="over" />
        </Transition>
      </template>
    </div>
    <div class="side">
      <template v-if="landscape">
        <SheetHost v-if="nav.sheet" class="beside" />
        <div v-else-if="other" class="screen">
          <component :is="other" />
        </div>
        <KitPicture v-else :playhead="playhead" />
      </template>
      <Dashboard :blink="playhead?.blink ?? 0" />
      <TabBar v-if="!nav.sheet" />
    </div>
  </div>
</template>

<style scoped>
.shell {
  display: flex;
  flex-direction: column;
  min-height: 0;
}

.stage {
  position: relative;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}

/* Upright the side's parts simply follow the stage. */
.side {
  display: contents;
}

/* A screen other than Pattern: its settings one under another, scrolling. */
.screen {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 12px;
}

.scrim {
  position: absolute;
  inset: 0;
  background: rgba(0, 0, 0, 0.4);
}

/* Up from the bottom, leaving a strip of the screen to tap away. */
.over {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  max-height: calc(100% - 28px);
}

.landscape {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
}

.landscape .side {
  display: flex;
  flex-direction: column;
  min-height: 0;
  border-left: 1px solid var(--line);
}

.beside {
  flex: 1;
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.2s;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

.rise-enter-active,
.rise-leave-active {
  transition: transform 0.2s ease-out;
}

.rise-enter-from,
.rise-leave-to {
  transform: translateY(100%);
}
</style>
