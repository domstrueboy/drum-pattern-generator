<script setup lang="ts">
// The Settings menu. Theme: four dark and four light, each a swatch of its
// own colours; a choice shows at once and the menu stays open to try
// another. Then Play with the screen off, and the language.
import { useLabels } from "../labels";
import { DARK, LIGHT, LOOKS, type Theme } from "../look";
import type { Language, SessionState } from "../session";
import { useSession } from "../useSession";
import MenuPanel from "./MenuPanel.vue";

defineProps<{ s: SessionState }>();
const { send } = useSession();
const t = useLabels();

const languages: Language[] = ["phone", "english", "russian"];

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

    <h3 class="section">{{ t.screenOff }}</h3>
    <div class="field">
      <div class="options">
        <button
          v-for="on in [true, false]"
          :key="String(on)"
          :class="{ selected: s.screenOff === on }"
          :aria-pressed="s.screenOff === on"
          @click="send({ type: 'screenOff', on })"
        >
          {{ on ? t.on : t.off }}
        </button>
      </div>
      <span class="caption">{{ s.screenOff ? t.screenOffHint.on : t.screenOffHint.off }}</span>
    </div>

    <h3 class="section">{{ t.language }}</h3>
    <div class="options">
      <button
        v-for="language in languages"
        :key="language"
        :class="{ selected: s.language === language }"
        :aria-pressed="s.language === language"
        @click="send({ type: 'language', language })"
      >
        {{ t.languages[language] }}
      </button>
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
