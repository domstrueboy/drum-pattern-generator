<script setup lang="ts">
// Bars: one button that says the pattern's length and Bar skip's variant
// and opens the bars' sheet; then, at the right edge, the notation
// stacked (≡) or in one line (↔), each press the other. On a phone the
// padlock in the corner holds the screen which way up it is, or lets it
// turn with the phone.
import { ROTATIONS } from "../domain/session";
import { useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import { useSession, useSessionState } from "../stores/useSession";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const { nav, toggleSheet } = useNav();
const orientation = window.DpgOrientation;

// Held: let it turn. Free: hold it the way up it is now.
function padlock() {
  const now = ROTATIONS[orientation?.rotation() ?? 0] ?? "portrait";
  send({ type: "rotationLock", rotation: s.value.rotationLock ? null : now });
}
</script>

<template>
  <div class="row bars">
    <button
      v-if="orientation"
      class="square turn"
      :aria-label="s.rotationLock ? t.freeRotation : t.holdRotation"
      :title="s.rotationLock ? t.freeRotation : t.holdRotation"
      @click="padlock"
    >
      {{ s.rotationLock ? "🔒" : "🔓" }}
    </button>
    <button
      class="open"
      :class="{ chosen: nav.sheet === 'bars' }"
      :aria-label="t.bars"
      @click="toggleSheet('bars')"
    >
      <span>{{ t.barsCount(s.bars) }}</span>
      <span v-if="s.barSkip" class="skip">
        {{ t.skipShort }} {{ s.barSkip.play }}-{{ s.barSkip.skip }}
      </span>
      <span aria-hidden="true">▴</span>
    </button>
    <button
      class="square view"
      :aria-label="s.view === 'stacked' ? t.stacked : t.scrolled"
      :title="s.view === 'stacked' ? t.stacked : t.scrolled"
      @click="send({ type: 'view', view: s.view === 'stacked' ? 'scrolled' : 'stacked' })"
    >
      {{ s.view === "stacked" ? "≡" : "↔" }}
    </button>
  </div>
</template>

<style scoped>
.bars {
  flex-wrap: nowrap;
}

.open {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 12px;
  white-space: nowrap;
}

.skip {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  color: var(--on);
}

/* The button's own colour when it's chosen (the sheet open). */
.chosen .skip {
  color: inherit;
}

.view {
  font-size: 18px;
}

.turn {
  font-size: 13px;
  color: var(--muted);
}
</style>
