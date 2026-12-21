<script setup lang="ts">
// The Settings screen. Theme: four dark and four light, each a swatch of
// its own colours; a choice shows at once, to try another. Then the
// corners, Play with the screen off, and the language.
import { DARK, LIGHT, LOOKS } from "../domain/look";
import type { Corners, Language, Theme } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import Field from "../ui/Field.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();

const corners: Corners[] = ["square", "round", "circle"];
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

  <h3 class="section">{{ t.corners }}</h3>
  <ChoiceRow
    :options="corners"
    :value="s.corners"
    :label="(c) => t.cornerNames[c]"
    @choose="(c) => send({ type: 'corners', corners: c })"
  />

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
}

/* A swatch is its theme's colours, so the chosen one is ticked, not filled. */
.swatch.chosen {
  font-weight: 700;
}

.swatch.chosen::before {
  content: "✓ ";
}
</style>
