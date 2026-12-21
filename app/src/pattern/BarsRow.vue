<script setup lang="ts">
// Bars: the pattern's length, Bar skip, then - apart from the count, at
// the right edge - the notation stacked (≡) or in one line (↔), each
// press the other. Bar skip off opens its variants; on, it names the one
// playing, and a press turns it off. On a phone the padlock in the corner
// holds the screen which way up it is, or lets it turn with the phone.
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
const COUNTS = [1, 2, 3, 4];

// Held: let it turn. Free: hold it the way up it is now.
function padlock() {
  const now = ROTATIONS[orientation?.rotation() ?? 0] ?? "portrait";
  send({ type: "rotationLock", rotation: s.value.rotationLock ? null : now });
}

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
    <ChoiceRow
      :options="COUNTS"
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
      :aria-label="t.barSkip"
      @click="barSkipPressed"
    >
      {{ s.barSkip ? `${s.barSkip.play}-${s.barSkip.skip}` : t.barSkipButton }}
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

.bar-skip {
  flex: 1;
  min-width: 0;
  padding: 0 8px;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.view {
  font-size: 18px;
}

.turn {
  font-size: 13px;
  color: var(--muted);
}
</style>
