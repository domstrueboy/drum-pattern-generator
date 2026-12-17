<script setup lang="ts">
// The notation: a bar a row (stacked) or all bars in one row (scrolled),
// with the count above, the note values over the notes, the konnakol
// under them, the playhead, and over it all the swing, when there is one.
// With the Notes grid open, it marks the beats the grid shows, and a tap
// moves the grid there.
import { computed, nextTick, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { useLabels } from "../labels";
import { drawBar, type BarLayout } from "../notation/drawBar";
import { LOOKS } from "../look";
import type { Playhead, SessionState } from "../session";
import { edge, useNotes } from "../useNotes";

const props = defineProps<{ s: SessionState; playhead: Playhead | null }>();
const t = useLabels();
const notes = useNotes();

const root = ref<HTMLElement | null>(null);
const staffs = ref<HTMLElement[]>([]);
const width = ref(0);
const height = ref(0);

// In landscape the panel's height is fixed by the screen, and one bar is
// drawn to fit it; in portrait the panel grows with what it holds.
const sideways = window.matchMedia("(orientation: landscape) and (min-width: 600px)");
const landscape = ref(sideways.matches);
const onTurn = () => (landscape.value = sideways.matches);
sideways.addEventListener("change", onTurn);

/** Room the count, values and konnakol take around each bar's notes. */
const TEXT_LINES = 59;
/** Room the swing mark takes, when there is one. */
const MARK_LINE = 16;
const layouts = shallowRef<BarLayout[]>([]);

const notation = computed(() => props.s.notation);

// "Swing 8: 67% · 16: 75%" - each level that isn't straight and has a
// note to move: none on the triplet grid, which plays even.
const swingMark = computed(() => {
  const { swing, limits } = props.s;
  const levels = (
    [
      ["8", swing.eighths, swing.eighthsMove],
      ["16", swing.sixteenths, swing.sixteenthsMove],
    ] as const
  )
    .filter(([, place, moves]) => moves && place > limits.swingStraight + 1e-4)
    .map(([notes, place]) => `${notes}: ${Math.round(place * 100)}%`);
  return levels.length ? `${t.swingMark} ${levels.join(" · ")}` : null;
});

// Bravura is bundled; VexFlow measures with it, so it must load first.
const fonts = document.fonts.load("30px Bravura");

let observer: ResizeObserver | undefined;
onMounted(() => {
  observer = new ResizeObserver(([entry]) => {
    width.value = Math.floor(entry.contentRect.width);
    height.value = Math.floor(entry.contentRect.height);
  });
  if (root.value) observer.observe(root.value);
});
onUnmounted(() => {
  observer?.disconnect();
  sideways.removeEventListener("change", onTurn);
});

const staffHeight = computed(() =>
  landscape.value && height.value > 0
    ? height.value - TEXT_LINES - (swingMark.value ? MARK_LINE : 0)
    : Infinity,
);

// A new snapshot every second carries the same notation; draw again only
// when what's drawn would change - its ink follows the theme.
const light = computed(() => LOOKS[props.s.theme].light);
const drawn = computed(() =>
  JSON.stringify([notation.value, width.value, props.s.view, staffHeight.value, light.value]),
);
watch(
  drawn,
  async () => {
    await fonts;
    await nextTick();
    if (width.value === 0) return;
    const { ticksPerBar, ticksPerBeat } = props.s;
    layouts.value = notation.value.bars.map((groups, i) =>
      drawBar(
        staffs.value[i],
        groups,
        i * ticksPerBar,
        ticksPerBar,
        ticksPerBeat,
        width.value,
        staffHeight.value,
      ),
    );
    notes.drawn.value = { layouts: layouts.value, width: width.value };
  },
  { immediate: true },
);

function inBar(tick: number, bar: number) {
  return Math.floor(tick / props.s.ticksPerBar) === bar;
}

const countRows = computed(() =>
  layouts.value.map((layout, bar) =>
    notation.value.count
      .filter((c) => inBar(c.tick, bar))
      .map((c) => ({
        x: layout.xAt(c.tick),
        label: c.label === "and" ? t.and : String(c.label.beat),
        beat: c.label !== "and",
      })),
  ),
);

const playheadAt = computed(() => {
  const p = props.playhead;
  if (!p) return null;
  const bar = Math.floor(p.tick / props.s.ticksPerBar);
  const layout = layouts.value[bar];
  return layout ? { bar, x: layout.xAt(p.tick) } : null;
});

// Scrolled: keep the bar being played in view.
watch(
  () => playheadAt.value?.bar,
  (bar) => {
    if (bar !== undefined && props.s.view === "scrolled") {
      root.value?.scrollTo({ left: bar * width.value, behavior: "smooth" });
    }
  },
);

// Where a span of `bar` starting at `tick` begins, for a grid of `step`.
function edgeIn(bar: number, tick: number, step: number): number {
  const from = bar * props.s.ticksPerBar;
  const to = from + props.s.ticksPerBar;
  return edge(layouts.value[bar], tick, step, { from, to, width: width.value });
}

// The beats the Notes grid shows, its columns' edges at theirs.
const band = computed(() => {
  const shown = notes.shown.value;
  if (!shown) return null;
  const bar = Math.floor(shown.from / props.s.ticksPerBar);
  if (!layouts.value[bar]) return null;
  const left = edgeIn(bar, shown.from, shown.step);
  return { bar, left, width: edgeIn(bar, shown.to, shown.step) - left };
});

// Scrolled: keep the bar the Notes grid shows in view, unless playing
// keeps the played one there.
watch(
  () => band.value?.bar,
  (bar) => {
    if (bar !== undefined && props.s.view === "scrolled" && !props.playhead) {
      root.value?.scrollTo({ left: bar * width.value, behavior: "smooth" });
    }
  },
);

// With the Notes grid open, a tap moves it to the beat tapped; closed, a
// tap does nothing - the grid opens only from its button.
function tapped(bar: number, event: MouseEvent) {
  if (!notes.open.value || !layouts.value[bar]) return;
  const { ticksPerBar, ticksPerBeat } = props.s;
  const x = event.clientX - (event.currentTarget as HTMLElement).getBoundingClientRect().left;
  let tick = bar * ticksPerBar;
  for (let at = tick; at < (bar + 1) * ticksPerBar; at += ticksPerBeat) {
    if (edgeIn(bar, at, props.s.noteStep) <= x) tick = at;
  }
  notes.focus.value = tick;
}

function value(label: string) {
  return label.replace("t", t.triplet);
}
</script>

<template>
  <section ref="root" class="notation" :class="s.view" :aria-label="t.notation">
    <div v-if="swingMark" class="swing-mark">{{ swingMark }}</div>
    <div class="bars">
      <div
        v-for="(_, bar) in notation.bars"
        :key="bar"
        class="bar"
        :style="{ width: `${width}px` }"
        @click="tapped(bar, $event)"
      >
        <div
          v-if="band?.bar === bar"
          class="band"
          :style="{ left: `${band.left}px`, width: `${band.width}px` }"
        ></div>
        <div class="line count">
          <span
            v-for="c in countRows[bar] ?? []"
            :key="c.x"
            :style="{ left: `${c.x}px` }"
            :class="{ beat: c.beat }"
          >
            {{ c.label }}
          </span>
        </div>
        <div class="line values">
          <template v-for="n in layouts[bar]?.notes ?? []" :key="n.tick">
            <span v-if="n.event.label" :style="{ left: `${n.x}px` }">
              {{ value(n.event.label) }}
            </span>
          </template>
        </div>
        <div
          :ref="(el) => (staffs[bar] = el as HTMLElement)"
          class="staff"
        ></div>
        <div class="line konnakol">
          <template v-for="n in layouts[bar]?.notes ?? []" :key="n.tick">
            <span
              v-if="n.event.konnakol"
              :class="{ ta: n.event.konnakol === 'ta' }"
              :style="{ left: `${n.x}px` }"
            >
              {{ t.syllables[n.event.konnakol] }}
            </span>
          </template>
        </div>
        <div
          v-if="playheadAt?.bar === bar"
          class="playhead"
          :style="{ transform: `translateX(${playheadAt.x}px)` }"
        ></div>
      </div>
    </div>
  </section>
</template>

<style scoped>
.notation {
  background: var(--sunk-deep);
  overflow-x: hidden;
}

.notation.scrolled {
  overflow-x: auto;
  scroll-snap-type: x mandatory;
}

.swing-mark {
  position: sticky;
  left: 0;
  width: max-content;
  height: 16px;
  padding: 0 6px;
  font-size: 13px;
  font-weight: 700;
  line-height: 16px;
  color: var(--muted);
}

.bars {
  display: flex;
  flex-direction: column;
}

.scrolled .bars {
  flex-direction: row;
  width: max-content;
}

.bar {
  position: relative;
  flex: none;
  scroll-snap-align: start;
  border-bottom: 1px solid var(--line-soft);
}

.scrolled .bar {
  border-bottom: none;
  border-right: 1px solid var(--line-soft);
}

.line {
  position: relative;
  font-weight: 700;
}

.line span {
  position: absolute;
  transform: translateX(-50%);
  white-space: nowrap;
}

.count {
  height: 20px;
  font-size: 20px;
  line-height: 20px;
  color: var(--muted);
}

.count .beat {
  color: var(--snare);
}

.values {
  height: 16px;
  font-size: 13px;
  line-height: 16px;
  color: var(--muted);
}

.staff {
  line-height: 0;
}

.konnakol {
  height: 22px;
  font-size: 20px;
  line-height: 20px;
  color: var(--muted);
}

.konnakol .ta {
  color: var(--snare);
}

.band {
  position: absolute;
  top: 0;
  bottom: 0;
  background: color-mix(in srgb, var(--on) 14%, transparent);
  pointer-events: none;
}

.playhead {
  position: absolute;
  top: 0;
  bottom: 0;
  left: 0;
  width: 2px;
  margin-left: -1px;
  background: var(--on);
  opacity: 0.8;
  pointer-events: none;
  will-change: transform;
}
</style>
