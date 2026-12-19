<script setup lang="ts">
// Edit's grid, laid over a bar of the notation: a see-through square
// on each drum's line in every column, the note drawn in its middle. A
// tap moves the note to its next kind, as step sequencers do.
import { computed } from "vue";
import type { BarLayout } from "../domain/notation/drawBar";
import { DRUMS, color, label } from "../domain/parts";
import type { DrumInstrument, Kind } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";

const props = defineProps<{
  /** The first column's tick. */
  from: number;
  /** Ticks a column. */
  step: number;
  /** Where the bar's notation drew its columns and the drums' lines. */
  layout: BarLayout;
}>();
const s = useSessionState();
const { send } = useSession();
const t = useLabels();

/** Each drum's kinds in the order taps go through them, none first. */
const CYCLES: Record<DrumInstrument, (Kind | null)[]> = {
  hiHat: [null, "normal", "accent"],
  snare: [null, "normal", "accent", "ghost"],
  kick: [null, "normal"],
};

/** What each drum plays where, from the notation. */
const played = computed(() => {
  const kinds = new Map<string, Kind>();
  for (const group of s.value.notation.bars.flat()) {
    for (const event of group.events) {
      for (const hit of event.hits) kinds.set(`${hit.instrument}@${event.tick}`, hit.kind);
    }
  }
  return kinds;
});

function kindAt(drum: DrumInstrument, tick: number): Kind | null {
  return played.value.get(`${drum}@${tick}`) ?? null;
}

const cells = computed(() => {
  const { square, columns, rows } = props.layout;
  return DRUMS.flatMap((drum, row) =>
    Array.from({ length: columns }, (_, i) => {
      const tick = props.from + i * props.step;
      return {
        drum,
        tick,
        kind: kindAt(drum, tick),
        edges: { first: i === 0, top: row === 0 },
        style: {
          left: `${i * square}px`,
          top: `${rows[drum] - square / 2}px`,
          width: `${square}px`,
          height: `${square}px`,
          "--drum": color(drum),
        },
      };
    }),
  );
});

function tap(drum: DrumInstrument, tick: number) {
  const cycle = CYCLES[drum];
  const kind = cycle[(cycle.indexOf(kindAt(drum, tick)) + 1) % cycle.length];
  send({ type: "note", instrument: drum, tick, kind });
}
</script>

<template>
  <div class="overlay">
    <button
      v-for="c in cells"
      :key="`${c.drum}-${c.tick}`"
      class="cell"
      :class="{ on: !!c.kind, first: c.edges.first, top: c.edges.top }"
      :style="c.style"
      :aria-label="`${label(t, c.drum)}: ${c.kind ? t.kinds[c.kind] : t.none}`"
      @click="tap(c.drum, c.tick)"
    ></button>
  </div>
</template>

<style scoped>
.overlay {
  position: absolute;
  inset: 0;
}

/*
 * See-through, so the note under it shows: one thin line between squares,
 * each drawn once - right and below, the first column's left and the top
 * row's top. A square with a note is tinted in its drum's colour.
 */
.cell {
  position: absolute;
  box-sizing: border-box;
  min-width: 0;
  min-height: 0;
  padding: 0;
  border: 0 solid color-mix(in srgb, var(--text) 30%, transparent);
  border-right-width: 1px;
  border-bottom-width: 1px;
  border-radius: 0;
  background: transparent;
}

.cell.first {
  border-left-width: 1px;
}

.cell.top {
  border-top-width: 1px;
}

.cell.on {
  background: color-mix(in srgb, var(--drum) 16%, transparent);
}

.cell:active {
  background: color-mix(in srgb, var(--drum) 32%, transparent);
}
</style>
