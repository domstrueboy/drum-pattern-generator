<script setup lang="ts">
// The open menu, whichever it is - a drum's, or one from the rows above
// the kit. It opens below the kit, maybe below the screen, so it scrolls
// into view: otherwise the press seems to do nothing.
import { nextTick, ref, watch } from "vue";
import { useNav } from "../stores/useNav";
import BarSkipMenu from "./BarSkipMenu.vue";
import CrashMenu from "./CrashMenu.vue";
import GroovesMenu from "./GroovesMenu.vue";
import HiHatMenu from "./HiHatMenu.vue";
import KickMenu from "./KickMenu.vue";
import SettingsMenu from "./SettingsMenu.vue";
import SnareMenu from "./SnareMenu.vue";
import SoundMenu from "./SoundMenu.vue";

const { menu } = useNav();

const panel = ref<HTMLElement | null>(null);
watch(menu, async (which) => {
  if (!which) return;
  await nextTick();
  panel.value?.scrollIntoView({ block: "nearest", behavior: "smooth" });
});
</script>

<template>
  <div v-if="menu" ref="panel" class="host">
    <HiHatMenu v-if="menu === 'hiHat'" />
    <SnareMenu v-else-if="menu === 'snare'" />
    <KickMenu v-else-if="menu === 'kick'" />
    <CrashMenu v-else-if="menu === 'crash'" />
    <BarSkipMenu v-else-if="menu === 'barSkip'" />
    <GroovesMenu v-else-if="menu === 'grooves'" />
    <SettingsMenu v-else-if="menu === 'settings'" />
    <SoundMenu v-else-if="menu === 'sound'" />
  </div>
</template>

<style scoped>
.host {
  min-width: 0;
  margin-top: 8px;
  border-radius: 8px;
  background: var(--raised);
}
</style>
