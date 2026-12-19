<script setup lang="ts">
// Bars: the pattern's length and Bar skip, then - apart from the count,
// at the right edge - stacked or scrolled. Bar skip is a toggle: off, it
// opens its menu; on, it turns off. On a phone the padlock in the corner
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
const { menu, toggleMenu } = useNav();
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
  else toggleMenu("barSkip");
}
</script>

<template>
  <div class="row">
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
      class="wide"
      :class="{ on: s.barSkip, chosen: menu === 'barSkip' }"
      @click="barSkipPressed"
    >
      {{ barSkip }}
    </button>
    <div class="group view">
      <button
        class="square"
        :class="{ chosen: s.view === 'stacked' }"
        :aria-label="t.stacked"
        :title="t.stacked"
        @click="send({ type: 'view', view: 'stacked' })"
      >
        ≡
      </button>
      <button
        class="square"
        :class="{ chosen: s.view === 'scrolled' }"
        :aria-label="t.scrolled"
        :title="t.scrolled"
        @click="send({ type: 'view', view: 'scrolled' })"
      >
        ↔
      </button>
    </div>
  </div>
</template>

<style scoped>
/* Apart from the bar count, so it doesn't read as another length. */
.view {
  margin-left: auto;
}

.turn {
  font-size: 13px;
  color: var(--muted);
}
</style>
