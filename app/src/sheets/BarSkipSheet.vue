<script setup lang="ts">
// Bar skip: Off, or one of its eight variants, each drawn as the bars it
// plays (■) and leaves silent (□). A choice plays at once and the sheet
// stays open, as the parts' do.
import { computed } from "vue";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();

/** A variant: bars played, then bars silent; `null` leaves a cell empty. */
type Variant = { play: number; skip: number };
const VARIANTS: (Variant | null)[] = [
  { play: 1, skip: 1 },
  { play: 2, skip: 1 },
  { play: 3, skip: 1 },
  { play: 1, skip: 2 },
  { play: 1, skip: 3 },
  null,
  { play: 2, skip: 2 },
  { play: 4, skip: 4 },
  { play: 8, skip: 8 },
];

const playing = computed(() => s.value.barSkip);
const isPlaying = (v: Variant) => playing.value?.play === v.play && playing.value?.skip === v.skip;

/** The variant's bars, played then silent: 8-8 drawn smaller to fit. */
const squares = (v: Variant) => [
  ...Array<boolean>(v.play).fill(true),
  ...Array<boolean>(v.skip).fill(false),
];
</script>

<template>
  <button :class="{ chosen: !playing }" @click="send({ type: 'barSkipOff' })">
    {{ t.off }}
  </button>
  <span class="hint">{{ t.barSkipHint }}</span>
  <div class="variants" role="group" :aria-label="t.barSkip">
    <template v-for="(v, i) in VARIANTS" :key="i">
      <button
        v-if="v"
        class="variant"
        :class="{ on: isPlaying(v) }"
        :aria-pressed="isPlaying(v)"
        @click="send({ type: 'barSkip', play: v.play, skip: v.skip })"
      >
        <span>{{ v.play }}-{{ v.skip }}</span>
        <span class="squares" :class="{ small: v.play + v.skip > 8 }" aria-hidden="true">
          <span v-for="(on, j) in squares(v)" :key="j" :class="{ on }"></span>
        </span>
      </button>
      <span v-else></span>
    </template>
  </div>
</template>

<style scoped>
.hint {
  font-size: 13px;
  color: var(--muted);
}

.variants {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 6px;
}

.variant {
  min-height: 48px;
  padding: 4px 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 5px;
  font-size: 16px;
}

.squares {
  display: flex;
  gap: 2px;
  --square: 6px;
}

.squares.small {
  --square: 4px;
}

.squares span {
  width: var(--square);
  height: var(--square);
  box-sizing: border-box;
  border: 1px solid currentColor;
  border-radius: 1px;
}

.squares span.on {
  background: currentColor;
}
</style>
