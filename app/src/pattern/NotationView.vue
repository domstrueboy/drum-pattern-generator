<script setup lang="ts">
// The notation: a bar a row (stacked) or all bars in one row (scrolled),
// with the count above, the note values over the notes, the konnakol
// under them, the playhead, and over it all the swing, when there is one,
// and - in one line - which bar is on screen and which is playing. The bar
// playing is kept in view, in one line or stacked.
// Every note sits in the middle of a column, the drums' lines a column's
// width apart: with Edit on, its squares lie over them, and
// nothing moves.
import { computed, nextTick, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { LOOKS } from "../domain/look";
import { noteColumns } from "../domain/notation/columns";
import { drawBar, type BarLayout } from "../domain/notation/drawBar";
import type { Playhead } from "../domain/session";
import { useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import { useSessionState } from "../stores/useSession";
import EditGrid from "./EditGrid.vue";

/** `fit`: the panel's height is fixed (the shell on its side), and one bar
 * is drawn to fit it; otherwise the panel grows with what it holds. */
const props = defineProps<{ playhead: Playhead | null; fit?: boolean }>();
const s = useSessionState();
const t = useLabels();
const { nav } = useNav();

const root = ref<HTMLElement | null>(null);
const staffs = ref<HTMLElement[]>([]);
const barRows = ref<HTMLElement[]>([]);
const width = ref(0);
const height = ref(0);

/** Room the count, values and konnakol take around each bar's notes. */
const TEXT_LINES = 59;
/** Room the line over the bars takes: the swing, which bar is on screen. */
const MARK_LINE = 16;
const layouts = shallowRef<BarLayout[]>([]);

const notation = computed(() => s.value.notation);

const step = computed(() => noteColumns(s.value, nav.edit).step);

// Room over the notes for what the groove has: the same in every bar, and
// nothing a tap could change, so the squares never move under a finger.
const headroom = computed(() => {
  const groups = notation.value.bars.flat();
  return {
    crash: groups.some((g) => g.events.some((e) => e.hits.some((h) => h.instrument === "crash"))),
    brackets: groups.some((g) => g.tuplet !== null),
  };
});

// "Swing 8: 67% · 16: 75%" - each level that isn't straight and has a
// note to move: none on the triplet grid, which plays even.
const swingMark = computed(() => {
  const { swing, limits } = s.value;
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

// In one line: the bar on screen, as the finger or the playhead left it.
const shown = ref(0);
function onScroll() {
  if (root.value && width.value > 0) shown.value = Math.round(root.value.scrollLeft / width.value);
}
const barCount = computed(() => notation.value.bars.length);
const showBarOf = computed(() => s.value.view === "scrolled" && barCount.value > 1);
const shownBar = computed(() => Math.min(shown.value, barCount.value - 1));
const headLine = computed(() => !!swingMark.value || showBarOf.value);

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
onUnmounted(() => observer?.disconnect());

const staffHeight = computed(() =>
  props.fit && height.value > 0
    ? height.value - TEXT_LINES - (headLine.value ? MARK_LINE : 0)
    : Infinity,
);

// A new snapshot every second carries the same notation; draw again only
// when what's drawn would change - its ink follows the theme.
const light = computed(() => LOOKS[s.value.theme].light);
const drawn = computed(() =>
  JSON.stringify([
    notation.value,
    step.value,
    width.value,
    s.value.view,
    staffHeight.value,
    light.value,
  ]),
);
watch(
  drawn,
  async () => {
    await fonts;
    await nextTick();
    if (width.value === 0) return;
    const { ticksPerBar, ticksPerBeat } = s.value;
    layouts.value = notation.value.bars.map((groups, i) =>
      drawBar(
        staffs.value[i],
        groups,
        i * ticksPerBar,
        ticksPerBar,
        ticksPerBeat,
        width.value,
        staffHeight.value,
        step.value,
        headroom.value,
      ),
    );
  },
  { immediate: true },
);

function inBar(tick: number, bar: number) {
  return Math.floor(tick / s.value.ticksPerBar) === bar;
}

const countRows = computed(() =>
  layouts.value.map((layout, i) =>
    notation.value.count
      .filter((c) => inBar(c.tick, i))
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
  const bar = Math.floor(p.tick / s.value.ticksPerBar);
  const layout = layouts.value[bar];
  return layout ? { bar, x: layout.xAt(p.tick) } : null;
});

// Keep the bar being played in view: in one line, it slides in; stacked,
// once it's out of sight - wholly or in part - it comes to the top.
watch(
  () => playheadAt.value?.bar,
  (bar) => {
    const panel = root.value;
    if (bar === undefined || !panel) return;
    if (s.value.view === "scrolled") {
      panel.scrollTo({ left: bar * width.value, behavior: "smooth" });
      return;
    }
    const row = barRows.value[bar];
    if (!row) return;
    const top = row.getBoundingClientRect().top - panel.getBoundingClientRect().top;
    if (top < 0 || top + row.offsetHeight > panel.clientHeight) {
      panel.scrollTo({ top: panel.scrollTop + top, behavior: "smooth" });
    }
  },
);

function value(label: string) {
  return label.replace("t", t.triplet);
}
</script>

<template>
  <section
    ref="root"
    class="notation"
    :class="s.view"
    :aria-label="t.notation"
    @scroll.passive="onScroll"
  >
    <div v-if="headLine" class="head" :style="{ width: `${width}px` }">
      <span class="mark">{{ swingMark }}</span>
      <span v-if="showBarOf" class="bar-of">
        {{ t.barOf(shownBar + 1, barCount) }}
        <span
          v-for="i in barCount"
          :key="i"
          class="dot"
          :class="{ shown: i - 1 === shownBar, playing: i - 1 === playheadAt?.bar }"
          aria-hidden="true"
        ></span>
      </span>
    </div>
    <div class="bars">
      <div
        v-for="(_, i) in notation.bars"
        :key="i"
        :ref="(el) => (barRows[i] = el as HTMLElement)"
        class="bar"
        :style="{ width: `${width}px` }"
      >
        <div class="line count">
          <span
            v-for="c in countRows[i] ?? []"
            :key="c.x"
            :style="{ left: `${c.x}px` }"
            :class="{ beat: c.beat }"
          >
            {{ c.label }}
          </span>
        </div>
        <div class="line values">
          <template v-for="n in layouts[i]?.notes ?? []" :key="n.tick">
            <span v-if="n.event.label" :style="{ left: `${n.x}px` }">
              {{ value(n.event.label) }}
            </span>
          </template>
        </div>
        <div class="staff-box">
          <div :ref="(el) => (staffs[i] = el as HTMLElement)" class="staff"></div>
          <EditGrid
            v-if="nav.edit.on && layouts[i]"
            :from="i * s.ticksPerBar"
            :step="step"
            :layout="layouts[i]"
          />
        </div>
        <div class="line konnakol">
          <template v-for="n in layouts[i]?.notes ?? []" :key="n.tick">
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
          v-if="playheadAt?.bar === i"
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

.head {
  position: sticky;
  left: 0;
  box-sizing: border-box;
  display: flex;
  justify-content: space-between;
  align-items: center;
  height: 16px;
  padding: 0 6px;
  font-size: 13px;
  font-weight: 700;
  line-height: 16px;
  color: var(--muted);
}

.bar-of {
  display: flex;
  align-items: center;
  gap: 5px;
  font-weight: 400;
}

/* Filled: the bar on screen. Ringed: the bar playing. */
.dot {
  width: 8px;
  height: 8px;
  box-sizing: border-box;
  border: 1px solid var(--muted);
  border-radius: 50%;
}

.dot.shown {
  background: var(--text);
  border-color: var(--text);
}

.dot.playing {
  border: 2px solid var(--on);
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

.staff-box {
  position: relative;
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
