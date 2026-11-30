<script setup lang="ts">
// A kit of our own, drawn from the drummer's seat: a stand-in for the
// photo, with only the drums the app plays. Tapping one opens its menu,
// as its button does; the one open is picked out, the others dim. While
// playing, each drum glows in its colour as it's heard - how brightly is
// Rust's call, this only draws it.
import { useLabels } from "../labels";
import type { DrumInstrument, Lit } from "../session";

type Drum = DrumInstrument | "crash";

const props = defineProps<{ selected: Drum | null; lit: Lit | null }>();
const emit = defineEmits<{ pick: [drum: Drum] }>();
const t = useLabels();

// Where a tap picks each drum: generous and not overlapping, each 56
// units or more across - 40 px at the drawing's smallest (0.72 scale).
const zones: { drum: Drum; points: string }[] = [
  { drum: "hiHat", points: "0,0 60,0 60,60 0,60" },
  { drum: "crash", points: "60,0 160,0 160,60 60,60" },
  { drum: "snare", points: "0,60 84,60 84,116 0,116" },
  { drum: "kick", points: "84,60 160,60 160,176 0,176 0,116 84,116" },
];

function label(drum: Drum): string {
  return drum === "crash" ? t.crash : t.instruments[drum];
}

const colors: Record<Drum, string> = {
  hiHat: "var(--hi-hat)",
  snare: "var(--snare)",
  kick: "var(--kick)",
  crash: "var(--crash)",
};

/** A drum's glow while playing: its light, 0 to 1, and its colour. */
function glow(drum: Drum): Record<string, string> {
  return { "--glow": String(props.lit?.[drum] ?? 0), "--c": colors[drum] };
}
</script>

<template>
  <svg class="drawing" :class="{ picking: selected }" viewBox="0 0 160 176">
    <!-- The crash's stand, behind the drums. -->
    <g class="stand">
      <path d="M98 16 V100" />
    </g>


    <g data-drum="crash" :class="{ selected: selected === 'crash' }" :style="glow('crash')">
      <g transform="rotate(-6 98 12)">
        <ellipse class="cymbal crash" cx="98" cy="12" rx="30" ry="5.5" />
        <ellipse class="bell" cx="98" cy="10.5" rx="6.5" ry="2.5" />
        <ellipse class="flash" cx="98" cy="12" rx="30" ry="5.5" />
      </g>
    </g>

    <g data-drum="kick" :class="{ selected: selected === 'kick' }" :style="glow('kick')">
      <g class="stand">
        <path d="M74 138 L60 170" />
        <path d="M146 138 L160 170" />
      </g>
      <circle class="shell kick" cx="110" cy="110" r="46" />
      <circle class="head" cx="110" cy="110" r="40" />
      <circle class="flash" cx="110" cy="110" r="40" />
      <circle class="port" cx="110" cy="110" r="12" />
      <g class="stand">
        <path d="M110 160 V130" />
      </g>
      <circle class="beater" cx="110" cy="127" r="4.5" />
      <rect class="pedal" x="100" y="158" width="20" height="12" rx="2" />
    </g>



    <g data-drum="snare" :class="{ selected: selected === 'snare' }" :style="glow('snare')">
      <g class="stand">
        <path d="M72 80 V150 M72 150 L56 170 M72 150 L88 170" />
      </g>
      <path class="shell" d="M42 58 V74 A30 9 0 0 0 102 74 V58 Z" />
      <path class="lugs" d="M50 64 V72 M62 66 V75 M82 66 V75 M94 64 V72" />
      <ellipse class="head snare" cx="72" cy="58" rx="30" ry="9" />
      <ellipse class="flash" cx="72" cy="58" rx="30" ry="9" />
    </g>

    <g data-drum="hiHat" :class="{ selected: selected === 'hiHat' }" :style="glow('hiHat')">
      <g class="stand">
        <path d="M34 8 V168 M34 150 L18 170 M34 150 L50 170" />
      </g>
      <ellipse class="cymbal hi-hat" cx="34" cy="26" rx="30" ry="4" />
      <ellipse class="cymbal hi-hat" cx="34" cy="20" rx="30" ry="4" />
      <ellipse class="bell" cx="34" cy="18.5" rx="6" ry="2.5" />
      <ellipse class="flash" cx="34" cy="23" rx="30" ry="7" />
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
/* The whole kit, as large as its place allows, centred. */
.drawing {
  display: block;
  width: 100%;
  height: 100%;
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

g[data-drum] {
  transition: opacity 0.15s;
}

/* A hit: the head or cymbal flashes its colour with a halo, fading as
   Rust says - only the flash glows, so the stands keep their grey. */
.flash {
  fill: var(--c);
  opacity: calc(var(--glow, 0) * 0.7);
  filter: drop-shadow(0 0 5px var(--c));
  pointer-events: none;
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
