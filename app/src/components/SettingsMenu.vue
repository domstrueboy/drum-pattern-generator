<script setup lang="ts">
// The Settings menu. Theme: four dark and four light, each a swatch of its
// own colours; a choice shows at once and the menu stays open to try
// another. Then Play with the screen off, and the language.
import { DARK, LIGHT, LOOKS } from "../domain/look";
import type { Language, Theme } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import Field from "../ui/Field.vue";
import MenuPanel from "./MenuPanel.vue";

const s = useSessionState();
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
    <Field v-for="row in rows" :key="row.label" class="theme-row" :caption="t.themeRows[row.label]">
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
    </Field>

    <h3 class="section">{{ t.screenOff }}</h3>
    <Field>
      <ChoiceRow
        :options="[true, false]"
        :value="s.screenOff"
        :label="(on) => (on ? t.on : t.off)"
        @choose="(on) => send({ type: 'screenOff', on })"
      />
      <span class="caption">{{ s.screenOff ? t.screenOffHint.on : t.screenOffHint.off }}</span>
    </Field>

    <h3 class="section">{{ t.language }}</h3>
    <ChoiceRow
      :options="languages"
      :value="s.language"
      :label="(language) => t.languages[language]"
      @choose="(language) => send({ type: 'language', language })"
    />
  </MenuPanel>
</template>

<style scoped>
.section {
  margin: 0 0 6px;
  font-size: 14px;
  font-weight: 600;
}

.theme-row + .theme-row {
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
