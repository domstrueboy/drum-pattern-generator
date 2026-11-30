<script setup lang="ts">
// The Settings menu. Theme: four dark and four light, each a swatch of its
// own colours; a choice shows at once and the menu stays open to try
// another. Play with the screen off joins it in step 8.
import { useLabels } from "../labels";
import { DARK, LIGHT, LOOKS, type Theme } from "../look";
import type { SessionState } from "../session";
import { useSession } from "../useSession";
import MenuPanel from "./MenuPanel.vue";

defineProps<{ s: SessionState }>();
const { send } = useSession();
const t = useLabels();

const rows: { label: "dark" | "light"; themes: Theme[] }[] = [
  { label: "dark", themes: DARK },
  { label: "light", themes: LIGHT },
];

function swatch(theme: Theme): Record<string, string> {
  const look = LOOKS[theme];
  return {
    background: `linear-gradient(160deg, ${look.from}, ${look.to})`,
    color: look.light ? "rgb(30, 41, 59)" : "rgb(203, 213, 225)",
  };
}
</script>

<template>
  <MenuPanel :title="t.settings">
    <h3 class="section">{{ t.theme }}</h3>
    <div v-for="row in rows" :key="row.label" class="field">
      <span class="caption">{{ t.themeRows[row.label] }}</span>
      <div class="options">
        <button
          v-for="theme in row.themes"
          :key="theme"
          class="swatch"
          :class="{ chosen: s.theme === theme }"
          :style="swatch(theme)"
          :aria-pressed="s.theme === theme"
          @click="send({ type: 'theme', theme })"
        >
          {{ t.themes[theme] }}
        </button>
      </div>
    </div>
  </MenuPanel>
</template>

<style scoped>
.section {
  margin: 0 0 6px;
  font-size: 14px;
  font-weight: 600;
}

.field + .field {
  margin-top: 8px;
}

.swatch {
  min-width: 76px;
  height: 44px;
  font-size: 13px;
  box-shadow: inset 0 0 0 1px var(--line);
}

/* The chosen one ringed in the ink colour, readable on either theme. */
.swatch.chosen {
  box-shadow:
    inset 0 0 0 1px var(--line),
    0 0 0 2px var(--text);
  font-weight: 600;
}
</style>
