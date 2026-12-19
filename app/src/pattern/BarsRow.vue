<script setup lang="ts">
// Bars: the pattern's length and Bar skip, then - apart from the count,
// at the right edge - the notation stacked (≡) or in one line (↔), each
// press the other. Bar skip is a toggle: off, it
// opens its sheet; on, it turns off. On a phone the padlock in the corner
// holds the screen which way up it is, or lets it turn with the phone.
import { computed } from "vue";
import { ROTATIONS } from "../domain/session";
import { useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const { nav, toggleSheet } = useNav();
const orientation = window.DpgOrientation;
const counts = [1, 2, 3, 4];

// Held: let it turn. Free: hold it the way up it is now.
function padlock() {
  const now = ROTATIONS[orientation?.rotation() ?? 0] ?? "portrait";
  send({ type: "rotationLock", rotation: s.value.rotationLock ? null : now });
}

// The button names the chosen variant once Bar skip is on.
const barSkip = computed(() =>
  s.value.barSkip ? `${s.value.barSkip.play}-${s.value.barSkip.skip}` : t.barSkip,
);

function barSkipPressed() {
  if (s.value.barSkip) send({ type: "barSkipOff" });
  else toggleSheet("barSkip");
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
    <span class="caption">{{ t.bars }}</span>
    <ChoiceRow
      :options="counts"
      :value="s.bars"
      :label="String"
      square
      dense
      :aria-label="t.bars"
      @choose="(count) => send({ type: 'bars', count })"
    />
    <button
      class="bar-skip"
      :class="{ on: s.barSkip, chosen: nav.sheet === 'barSkip' }"
      @click="barSkipPressed"
    >
      {{ barSkip }}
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
/* One line in every language: Bar skip gives way first. */
.bars {
  flex-wrap: nowrap;
}

/* Apart from the bar count, so it doesn't read as another length. */
.view {
  margin-left: auto;
  font-size: 18px;
}

.bar-skip {
  min-width: 0;
  padding: 0 10px;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.turn {
  font-size: 13px;
  color: var(--muted);
}
</style>
