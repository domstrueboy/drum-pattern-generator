<script setup lang="ts">
// The open menu, whichever it is - a drum's, or one from the rows above
// the kit. It opens below the kit, maybe below the screen, so it scrolls
// into view: otherwise the press seems to do nothing.
import { nextTick, ref, watch } from "vue";
import type { SessionState } from "../session";
import { useMenu } from "../useMenu";
import BarSkipMenu from "./BarSkipMenu.vue";
import CrashMenu from "./CrashMenu.vue";
import GroovesMenu from "./GroovesMenu.vue";
import HiHatMenu from "./HiHatMenu.vue";
import KickMenu from "./KickMenu.vue";
import SettingsMenu from "./SettingsMenu.vue";
import SnareMenu from "./SnareMenu.vue";
import SoundMenu from "./SoundMenu.vue";

defineProps<{ s: SessionState }>();
const { menu } = useMenu();

const panel = ref<HTMLElement | null>(null);
watch(menu, async (which) => {
  if (!which) return;
  await nextTick();
  panel.value?.scrollIntoView({ block: "nearest", behavior: "smooth" });
});
</script>

<template>
  <div v-if="menu" ref="panel" class="host">
    <HiHatMenu v-if="menu === 'hiHat'" :s="s" />
    <SnareMenu v-else-if="menu === 'snare'" :s="s" />
    <KickMenu v-else-if="menu === 'kick'" :s="s" />
    <CrashMenu v-else-if="menu === 'crash'" :s="s" />
    <BarSkipMenu v-else-if="menu === 'barSkip'" :s="s" />
    <GroovesMenu v-else-if="menu === 'grooves'" :s="s" />
    <SettingsMenu v-else-if="menu === 'settings'" :s="s" />
    <SoundMenu v-else :s="s" />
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
