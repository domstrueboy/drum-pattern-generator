<script setup lang="ts">
// Bars: the pattern's length, Bar skip and Notes, then - apart from the
// count, at the right edge - stacked or scrolled. Bar skip is a toggle:
// off, it opens its menu; on, it turns off. Notes opens the grid under the
// notation and closes it. On a phone the padlock in the corner holds the
// screen which way up it is, or lets it turn with the phone.
import { computed } from "vue";
import { useLabels } from "../labels";
import { ROTATIONS, type SessionState } from "../session";
import { useMenu } from "../useMenu";
import { useNotes } from "../useNotes";
import { useSession } from "../useSession";

const props = defineProps<{ s: SessionState }>();
const { send } = useSession();
const t = useLabels();
const { menu, open } = useMenu();
const { open: notes } = useNotes();
const orientation = window.DpgOrientation;

// Held: let it turn. Free: hold it the way up it is now.
function padlock() {
  const now = ROTATIONS[orientation?.rotation() ?? 0] ?? "portrait";
  send({ type: "rotationLock", rotation: props.s.rotationLock ? null : now });
}

// The button names the chosen variant once Bar skip is on.
const barSkip = computed(() =>
  props.s.barSkip ? `${props.s.barSkip.play}-${props.s.barSkip.skip}` : t.barSkip,
);

function barSkipPressed() {
  if (props.s.barSkip) send({ type: "barSkipOff" });
  else open(menu.value === "barSkip" ? null : "barSkip");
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
    <div class="group">
      <button
        v-for="n in 4"
        :key="n"
        class="square"
        :class="{ selected: s.bars === n }"
        @click="send({ type: 'bars', count: n })"
      >
        {{ n }}
      </button>
    </div>
    <button
      class="wide"
      :class="{ on: s.barSkip, selected: menu === 'barSkip' }"
      @click="barSkipPressed"
    >
      {{ barSkip }}
    </button>
    <button class="wide" :class="{ selected: notes }" @click="notes = !notes">
      ✎ {{ t.notes }}
    </button>
    <div class="group view">
      <button
        class="square"
        :class="{ selected: s.view === 'stacked' }"
        :aria-label="t.stacked"
        :title="t.stacked"
        @click="send({ type: 'view', view: 'stacked' })"
      >
        ≡
      </button>
      <button
        class="square"
        :class="{ selected: s.view === 'scrolled' }"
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
