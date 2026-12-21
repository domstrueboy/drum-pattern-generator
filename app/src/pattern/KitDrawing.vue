<script setup lang="ts">
// A kit of our own, drawn from the drummer's seat: a stand-in for the
// photo, with only the drums the app plays. Tapping one opens its menu,
// as its button does; the one open is picked out, the others dim. While
// playing, each drum glows in its colour as it's heard - how brightly is
// Rust's call, this only draws it.
import { color, label } from "../domain/parts";
import { useLabels } from "../labels";
import type { Instrument, Lit } from "../domain/session";

const props = defineProps<{ selected: Instrument | null; lit: Lit | null }>();
const emit = defineEmits<{ pick: [drum: Instrument] }>();
const t = useLabels();

// Where a tap picks each drum: generous, not overlapping, and around
// what's drawn - the cymbals above y 42, the snare's whole head and shell
// below it, the kick wherever it shows. Each is 42 units or more across,
// about 50 px as the drawing is shown; the part buttons are the 40 px way in.
const zones: { drum: Instrument; points: string }[] = [
  { drum: "hiHat", points: "0,0 66,0 66,42 0,42" },
  { drum: "crash", points: "66,0 160,0 160,42 66,42" },
  { drum: "snare", points: "0,42 104,42 104,96 0,96" },
  { drum: "kick", points: "104,42 160,42 160,176 0,176 0,96 104,96" },
];

/** A drum's glow while playing: its light, 0 to 1, and its colour. */
function glow(drum: Instrument): Record<string, string> {
  return { "--glow": String(props.lit?.[drum] ?? 0), "--c": color(drum) };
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
        <path d="M72 86 V150 M72 150 L56 170 M72 150 L88 170" />
      </g>
      <path class="shell" d="M42 58 V80 A30 9 0 0 0 102 80 V58 Z" />
      <path class="lugs" d="M50 65 V78 M62 67 V81 M82 67 V81 M94 65 V78" />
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
      :aria-label="label(t, z.drum)"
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
  stroke: color-mix(in srgb, var(--kit-metal) 35%, transparent);
  stroke-width: 2;
}

.cymbal {
  fill: color-mix(in srgb, var(--kit-brass) 30%, transparent);
  stroke: color-mix(in srgb, var(--kit-brass) 65%, transparent);
  stroke-width: 1.5;
}

.bell {
  fill: color-mix(in srgb, var(--kit-brass) 55%, transparent);
}

.shell {
  fill: var(--kit-shell);
  stroke: color-mix(in srgb, var(--kit-metal) 40%, transparent);
  stroke-width: 1.5;
}

.head {
  fill: var(--kit-head);
  stroke: color-mix(in srgb, var(--kit-metal) 45%, transparent);
  stroke-width: 1.5;
}

.port {
  fill: var(--kit-shell);
  stroke: color-mix(in srgb, var(--kit-metal) 25%, transparent);
}

.lugs {
  stroke: color-mix(in srgb, var(--kit-metal) 50%, transparent);
  stroke-width: 2.5;
}

.beater {
  fill: color-mix(in srgb, var(--kit-metal) 60%, transparent);
}

.pedal {
  fill: color-mix(in srgb, var(--kit-metal) 30%, transparent);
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
  filter: drop-shadow(0 0 3px color-mix(in srgb, var(--text) 55%, transparent));
}

.zone {
  fill: transparent;
  cursor: pointer;
  outline: none;
}

.zone:focus-visible {
  stroke: var(--text);
  stroke-dasharray: 3 3;
}
</style>
