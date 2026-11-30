<script setup lang="ts">
// A kit of our own, drawn from the drummer's seat: a stand-in for the
// photo. The hi-hat, snare, kick and crash are the buttons for their
// menus; the one open is lit, the others dim. Each drum is a group
// named by `data-drum`, for step 7's highlights.
import { useLabels } from "../labels";
import type { DrumInstrument } from "../session";

type Drum = DrumInstrument | "crash";

defineProps<{ selected: Drum | null }>();
const emit = defineEmits<{ pick: [drum: Drum] }>();
const t = useLabels();

// Where a tap picks each drum: generous and not overlapping, so each is
// at least 40 px across at the drawing's smallest (184 px wide).
const zones: { drum: Drum; points: string }[] = [
  { drum: "hiHat", points: "0,0 64,0 64,56 40,56 40,176 0,176" },
  { drum: "crash", points: "64,0 160,0 160,56 64,56" },
  { drum: "snare", points: "40,56 108,56 108,108 64,108 64,176 40,176" },
  { drum: "kick", points: "108,56 160,56 160,176 64,176 64,108 108,108" },
];

function label(drum: Drum): string {
  return drum === "crash" ? t.crash : t.instruments[drum];
}
</script>

<template>
  <svg class="drawing" :class="{ picking: selected }" viewBox="0 0 240 176">
    <!-- Stands behind the drums. -->
    <g class="stand">
      <path d="M98 16 V100" />
      <path d="M210 34 V88" />
    </g>

    <g data-drum="ride" class="extra">
      <ellipse class="cymbal" cx="210" cy="30" rx="26" ry="5" />
      <ellipse class="bell" cx="210" cy="28.5" rx="6" ry="2.5" />
    </g>

    <g data-drum="crash" :class="{ selected: selected === 'crash' }">
      <g transform="rotate(-6 98 12)">
        <ellipse class="cymbal crash" cx="98" cy="12" rx="30" ry="5.5" />
        <ellipse class="bell" cx="98" cy="10.5" rx="6.5" ry="2.5" />
      </g>
    </g>

    <g data-drum="kick" :class="{ selected: selected === 'kick' }">
      <g class="stand">
        <path d="M74 138 L60 170" />
        <path d="M146 138 L160 170" />
      </g>
      <circle class="shell kick" cx="110" cy="110" r="46" />
      <circle class="head" cx="110" cy="110" r="40" />
      <circle class="port" cx="110" cy="110" r="12" />
      <g class="stand">
        <path d="M110 160 V130" />
      </g>
      <circle class="beater" cx="110" cy="127" r="4.5" />
      <rect class="pedal" x="100" y="158" width="20" height="12" rx="2" />
    </g>

    <g data-drum="tom" class="extra">
      <g class="stand">
        <path d="M164 68 L154 78" />
      </g>
      <path class="shell" d="M148 46 V62 A22 7 0 0 0 192 62 V46 Z" />
      <ellipse class="head plain" cx="170" cy="46" rx="22" ry="7" />
    </g>

    <g data-drum="floorTom" class="extra">
      <g class="stand">
        <path d="M184 128 L178 170" />
        <path d="M226 128 L232 170" />
      </g>
      <path class="shell" d="M179 96 V128 A26 8 0 0 0 231 128 V96 Z" />
      <ellipse class="head plain" cx="205" cy="96" rx="26" ry="8" />
    </g>

    <g data-drum="snare" :class="{ selected: selected === 'snare' }">
      <g class="stand">
        <path d="M72 80 V150 M72 150 L56 170 M72 150 L88 170" />
      </g>
      <path class="shell" d="M42 58 V74 A30 9 0 0 0 102 74 V58 Z" />
      <path class="lugs" d="M50 64 V72 M62 66 V75 M82 66 V75 M94 64 V72" />
      <ellipse class="head snare" cx="72" cy="58" rx="30" ry="9" />
    </g>

    <g data-drum="hiHat" :class="{ selected: selected === 'hiHat' }">
      <g class="stand">
        <path d="M34 8 V168 M34 150 L18 170 M34 150 L50 170" />
      </g>
      <ellipse class="cymbal hi-hat" cx="34" cy="26" rx="30" ry="4" />
      <ellipse class="cymbal hi-hat" cx="34" cy="20" rx="30" ry="4" />
      <ellipse class="bell" cx="34" cy="18.5" rx="6" ry="2.5" />
    </g>

    <polygon
      v-for="z in zones"
      :key="z.drum"
      class="zone"
      :points="z.points"
      role="button"
      tabindex="0"
      :aria-label="label(z.drum)"
      :aria-pressed="selected === z.drum"
      @click="emit('pick', z.drum)"
      @keydown.enter.prevent="emit('pick', z.drum)"
      @keydown.space.prevent="emit('pick', z.drum)"
    />
  </svg>
</template>

<style scoped>
/* The whole kit, as wide as its place. */
.drawing {
  display: block;
  width: 100%;
  height: auto;
  fill: none;
  stroke-linecap: round;
  stroke-linejoin: round;
}

.stand path {
  stroke: rgba(205, 210, 220, 0.35);
  stroke-width: 2;
}

.cymbal {
  fill: rgba(214, 178, 94, 0.3);
  stroke: rgba(214, 178, 94, 0.65);
  stroke-width: 1.5;
}

.bell {
  fill: rgba(214, 178, 94, 0.55);
}

.shell {
  fill: rgb(46, 52, 70);
  stroke: rgba(205, 210, 220, 0.4);
  stroke-width: 1.5;
}

.head {
  fill: rgb(70, 76, 94);
  stroke: rgba(225, 228, 236, 0.45);
  stroke-width: 1.5;
}

.port {
  fill: rgb(46, 52, 70);
  stroke: rgba(225, 228, 236, 0.25);
}

.lugs {
  stroke: rgba(205, 210, 220, 0.5);
  stroke-width: 2.5;
}

.beater {
  fill: rgba(225, 228, 236, 0.6);
}

.pedal {
  fill: rgba(205, 210, 220, 0.3);
}

/* Each instrument with a button wears its colour, as the button does. */
.hi-hat {
  stroke: var(--hi-hat);
}

.crash {
  stroke: var(--crash);
}

.head.snare {
  stroke: var(--snare);
  stroke-width: 2.5;
}

.shell.kick {
  stroke: var(--kick);
  stroke-width: 3;
}

.extra {
  opacity: 0.75;
}

g[data-drum] {
  transition: opacity 0.15s;
}

/* A menu open: its drum lit, the rest of the kit stepping back. */
.picking g[data-drum]:not(.selected) {
  opacity: 0.35;
}

.selected {
  filter: drop-shadow(0 0 3px rgba(255, 255, 255, 0.55));
}

.zone {
  fill: transparent;
  cursor: pointer;
  outline: none;
}

.zone:focus-visible {
  stroke: var(--selected);
  stroke-dasharray: 3 3;
}
</style>
