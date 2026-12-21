<script setup lang="ts">
// The screens: Pattern, Sound, Grooves, Settings - an icon and a name
// each, the one showing marked.
import { useLabels } from "../labels";
import { type Tab, useNav } from "../stores/useNav";

const { nav, goTo } = useNav();
const t = useLabels();

/** Each tab and its icon's strokes, on a 24 px grid. */
const TABS: { tab: Tab; icon: string[] }[] = [
  {
    tab: "pattern",
    icon: ["M9 18V5l12-2v13", "M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0", "M15 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0"],
  },
  { tab: "sound", icon: ["M11 5 6 9H2v6h4l5 4z", "M15.5 8.5a5 5 0 0 1 0 7", "M19 5a10 10 0 0 1 0 14"] },
  { tab: "grooves", icon: ["M8 6h13", "M8 12h13", "M8 18h13", "M3 6h.01", "M3 12h.01", "M3 18h.01"] },
  {
    tab: "settings",
    icon: ["M4 21v-7", "M4 10V3", "M12 21v-9", "M12 8V3", "M20 21v-5", "M20 12V3", "M1 14h6", "M9 8h6", "M17 16h6"],
  },
];
</script>

<template>
  <nav class="tabs" :aria-label="t.screens">
    <button
      v-for="{ tab, icon } in TABS"
      :key="tab"
      :class="{ current: nav.tab === tab }"
      :aria-current="nav.tab === tab ? 'page' : undefined"
      @click="goTo(tab)"
    >
      <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
        <path :d="icon.join(' ')" />
      </svg>
      <span>{{ t[tab] }}</span>
    </button>
  </nav>
</template>

<style scoped>
.tabs {
  flex: none;
  display: flex;
  background: var(--sunk-deep);
}

button {
  flex: 1;
  min-height: 52px;
  padding: 6px 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  /* As much room over the icon as under the name. */
  justify-content: center;
  gap: 2px;
  /* A tab is a strip of the bar, square at any --radius. */
  border-radius: 0;
  background: transparent;
  color: var(--muted);
  font-size: 12px;
}

/* The tab showing: filled, as a chosen option is. */
.current {
  background: var(--chosen);
  color: var(--on-chosen);
}

svg {
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
  stroke-linecap: round;
  stroke-linejoin: round;
}
</style>
