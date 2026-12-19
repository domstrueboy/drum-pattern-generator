<script setup lang="ts">
// Bar skip's variants: play N bars, then M silent. Invert turns the first
// column round (1-1, 1-2, 1-3). A choice closes the menu.
import { computed, ref } from "vue";
import { useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import MenuPanel from "./MenuPanel.vue";

const s = useSessionState();
const { send } = useSession();
const { openMenu } = useNav();
const t = useLabels();

/** A variant: bars played, then bars silent. */
type Variant = [play: number, skip: number];

const inverted = ref(s.value.barSkip !== null && s.value.barSkip.play < s.value.barSkip.skip);
const first = computed(() =>
  [1, 2, 3].map((n): Variant => (inverted.value ? [1, n] : [n, 1])),
);
const second = [2, 4, 8].map((n): Variant => [n, n]);

/** The variant playing, if Bar skip is on. */
const playing = computed((): Variant | null =>
  s.value.barSkip ? [s.value.barSkip.play, s.value.barSkip.skip] : null,
);

const name = ([play, skip]: Variant) => `${play}-${skip}`;

function choose([play, skip]: Variant) {
  send({ type: "barSkip", play, skip });
  openMenu(null);
}
</script>

<template>
  <MenuPanel :title="t.barSkip">
    <div class="columns">
      <ChoiceRow
        class="column"
        :options="first"
        :value="playing"
        :label="name"
        :key-of="name"
        tone="on"
        column
        @choose="choose"
      >
        <button
          class="wide"
          :class="{ chosen: inverted }"
          :aria-label="t.invert"
          :title="t.invert"
          @click="inverted = !inverted"
        >
          ⇄
        </button>
      </ChoiceRow>
      <ChoiceRow
        class="column"
        :options="second"
        :value="playing"
        :label="name"
        :key-of="name"
        tone="on"
        column
        @choose="choose"
      />
    </div>
  </MenuPanel>
</template>

<style scoped>
.columns {
  display: flex;
  gap: 8px;
}

/* Every variant as wide, the invert button with them. */
.column {
  --choice-width: 88px;
}

.column .wide {
  min-width: 88px;
}
</style>
