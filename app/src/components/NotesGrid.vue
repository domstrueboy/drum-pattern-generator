<script setup lang="ts">
// Notes by hand, right under the notation: a grid, a row a drum in the
// kit's order and colours, a column a step of the groove's finest note -
// 8ths, or 16ths once it has one or **16** asks for them (triplets on the
// triplet grid). The whole bar, each column under its note, when every
// column keeps 40 px; else as many whole beats as fit. A tap moves the
// cell to its next kind, as step sequencers do. Apart from the menus: a
// drum's stays open under the kit.
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { DRUMS, color, label } from "../instruments";
import { useLabels } from "../labels";
import type { DrumInstrument, Kind, SessionState } from "../session";
import { edge, useNotes } from "../useNotes";
import { useSession } from "../useSession";

const props = defineProps<{ s: SessionState }>();
const { send } = useSession();
const { open, focus, fine, shown, drawn } = useNotes();
const t = useLabels();

/** Each drum's kinds in the order taps go through them, none first. */
const CYCLES: Record<DrumInstrument, (Kind | null)[]> = {
  hiHat: [null, "normal", "accent"],
  snare: [null, "normal", "accent", "ghost"],
  kick: [null, "normal"],
};

/** No cell narrower: every tappable thing keeps 40 px. */
const CELL = 40;

const panel = ref<HTMLElement | null>(null);
const grid = ref<HTMLElement | null>(null);
const width = ref(0);
let observer: ResizeObserver | undefined;
onMounted(() => {
  observer = new ResizeObserver(([entry]) => (width.value = entry.contentRect.width));
  if (grid.value) observer.observe(grid.value);
  // Upright the page scrolls, and the grid may open below the screen. On
  // its side the page never scrolls: the grid is in view.
  if (!window.matchMedia("(orientation: landscape) and (min-width: 600px)").matches) {
    panel.value?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
});
onUnmounted(() => {
  observer?.disconnect();
  shown.value = null;
});

/** 16ths, or 16th triplets, on the triplet grid: its step is 2 ticks. */
const fineName = computed(() => `16${props.s.noteStep === 2 ? t.triplet : ""}`);

// A note off the 8ths needs the finer grid: it can't be turned off then,
// or the note would have no column.
const needsFine = computed(() =>
  props.s.notation.bars
    .flat()
    .flatMap((g) => g.events)
    .some((e) => !e.rest && e.tick % (2 * props.s.noteStep) !== 0),
);
const isFine = computed(() => fine.value || needsFine.value);
const step = computed(() => (isFine.value ? 1 : 2) * props.s.noteStep);

const length = computed(() => props.s.bars * props.s.ticksPerBar);
const at = computed(() => Math.min(Math.max(focus.value, 0), length.value - 1));

// The whole bar, each column's edges where the notation drew its note's:
// its columns' widths, or `null` when one would be under 40 px.
const aligned = computed(() => {
  const { ticksPerBar } = props.s;
  const bar = Math.floor(at.value / ticksPerBar);
  const layout = drawn.value.layouts[bar];
  if (!layout || drawn.value.width === 0 || width.value === 0) return null;
  const span = { from: bar * ticksPerBar, to: (bar + 1) * ticksPerBar, width: drawn.value.width };
  const scale = width.value / drawn.value.width;
  const edges: number[] = [];
  for (let tick = span.from; tick <= span.to; tick += step.value) {
    edges.push(edge(layout, tick, step.value, span) * scale);
  }
  const widths = edges.slice(1).map((x, i) => x - edges[i]);
  return widths.every((w) => w >= CELL) ? widths : null;
});

// Else the most whole beats that fit, dividing the bar evenly: half a bar
// of 16ths on a phone, a beat of 16th triplets.
const pageTicks = computed(() => {
  const { ticksPerBar, ticksPerBeat } = props.s;
  if (aligned.value) return ticksPerBar;
  const beats = ticksPerBar / ticksPerBeat;
  const perBeat = ticksPerBeat / step.value;
  for (let n = beats; n > 1; n--) {
    if (beats % n === 0 && n * perBeat * CELL <= width.value) return n * ticksPerBeat;
  }
  return ticksPerBeat;
});

const start = computed(() => at.value - (at.value % pageTicks.value));

watch(
  [start, pageTicks, step],
  ([from, ticks, by]) => (shown.value = { from, to: from + ticks, step: by }),
  { immediate: true },
);

const place = computed(() => {
  const { ticksPerBar, ticksPerBeat } = props.s;
  const bar = Math.floor(start.value / ticksPerBar) + 1;
  if (pageTicks.value === ticksPerBar) return t.notesPlace(bar, null);
  const inBar = start.value % ticksPerBar;
  return t.notesPlace(bar, [inBar / ticksPerBeat + 1, (inBar + pageTicks.value) / ticksPerBeat]);
});

function move(by: number) {
  focus.value = start.value + by * pageTicks.value;
}

const template = computed(() =>
  aligned.value
    ? aligned.value.map((w) => `${w}px`).join(" ")
    : `repeat(${pageTicks.value / step.value}, minmax(${CELL}px, 1fr))`,
);

const columns = computed(() => {
  const { ticksPerBeat } = props.s;
  const count = new Map(
    props.s.notation.count.map((c) => [c.tick, c.label === "and" ? t.and : String(c.label.beat)]),
  );
  return Array.from({ length: pageTicks.value / step.value }, (_, i) => {
    const tick = start.value + i * step.value;
    return { tick, count: count.get(tick) ?? "", beat: tick % ticksPerBeat === 0 };
  });
});

/** What each drum plays where, from the notation. */
const played = computed(() => {
  const kinds = new Map<string, Kind>();
  for (const group of props.s.notation.bars.flat()) {
    for (const event of group.events) {
      for (const hit of event.hits) kinds.set(`${hit.instrument}@${event.tick}`, hit.kind);
    }
  }
  return kinds;
});

function kindAt(drum: DrumInstrument, tick: number): Kind | null {
  return played.value.get(`${drum}@${tick}`) ?? null;
}

function tap(drum: DrumInstrument, tick: number) {
  const cycle = CYCLES[drum];
  const kind = cycle[(cycle.indexOf(kindAt(drum, tick)) + 1) % cycle.length];
  send({ type: "note", instrument: drum, tick, kind });
}

function cellLabel(drum: DrumInstrument, count: string, kind: Kind | null): string {
  return `${label(t, drum)}, ${count || "·"}: ${kind ? t.kinds[kind] : t.none}`;
}

const GLYPHS: Record<Kind, string> = { normal: "", accent: ">", ghost: "( )" };

function glyph(drum: DrumInstrument, tick: number): string {
  const kind = kindAt(drum, tick);
  return kind ? GLYPHS[kind] : "";
}
</script>

<template>
  <section ref="panel" class="notes" :aria-label="t.notes">
    <div class="place">
      <button
        class="square"
        :disabled="start === 0"
        :aria-label="t.previousPlace"
        :title="t.previousPlace"
        @click="move(-1)"
      >
        ‹
      </button>
      <span>{{ place }}</span>
      <button
        class="square"
        :disabled="start + pageTicks >= length"
        :aria-label="t.nextPlace"
        :title="t.nextPlace"
        @click="move(1)"
      >
        ›
      </button>
      <button
        class="square"
        :class="{ selected: isFine }"
        :disabled="needsFine"
        :aria-label="t.fineGrid"
        :title="t.fineGrid"
        @click="fine = !fine"
      >
        {{ fineName }}
      </button>
      <button class="square" :aria-label="t.close" :title="t.close" @click="open = false">
        ✕
      </button>
    </div>

    <div ref="grid" class="grid" :style="{ gridTemplateColumns: template }">
      <span v-for="c in columns" :key="`count-${c.tick}`" class="count" :class="{ beat: c.beat }">
        {{ c.count }}
      </span>
      <template v-for="drum in DRUMS" :key="drum">
        <button
          v-for="c in columns"
          :key="`${drum}-${c.tick}`"
          class="cell"
          :class="[kindAt(drum, c.tick) ?? 'empty', { beat: c.beat }]"
          :style="{ '--drum': color(drum) }"
          :aria-label="cellLabel(drum, c.count, kindAt(drum, c.tick))"
          @click="tap(drum, c.tick)"
        >
          {{ glyph(drum, c.tick) }}
        </button>
      </template>
    </div>
  </section>
</template>

<style scoped>
.notes {
  display: flex;
  flex-direction: column;
  gap: 8px;
  /* Edge to edge, as the notation is: the columns sit under its notes. */
  padding: 8px 0 0;
  background: var(--raised);
  border-bottom: 1px solid var(--line-soft);
}

.place {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 8px;
}

.place span {
  flex: 1;
  min-width: 0;
  text-align: center;
  font-size: 15px;
}

/*
 * One column a step, at least 40 px - under its note, or evenly spread;
 * the cells touch. A beat's first column has a stronger edge.
 */
.grid {
  display: grid;
  grid-auto-rows: 40px;
  grid-template-rows: 20px;
}

.count {
  font-size: 13px;
  font-weight: 700;
  line-height: 20px;
  text-align: center;
  color: var(--muted);
}

.count.beat {
  color: var(--snare);
}

/*
 * A note in the drum's full colour, ringed in the page's so notes side by
 * side stay apart; an accent marked on it in the page's colour; a ghost
 * note outlined. Each reads in any theme.
 */
.cell {
  min-width: 0;
  padding: 0;
  border-radius: 0;
  border: 1px solid color-mix(in srgb, var(--drum) 30%, transparent);
  border-left-width: 0;
  background: transparent;
  color: var(--drum);
  font-size: 17px;
  font-weight: 800;
}

.cell.beat {
  border-left: 2px solid color-mix(in srgb, var(--drum) 60%, transparent);
}

.cell.normal,
.cell.accent {
  background: var(--drum);
  box-shadow: inset 0 0 0 3px var(--bg);
  color: var(--bg);
}

.cell.ghost {
  box-shadow: inset 0 0 0 2px var(--drum);
}
</style>
