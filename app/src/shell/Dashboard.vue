<script setup lang="ts">
// The dashboard, on every screen: the tempo - by 5 or by 1, held to keep
// stepping - and Tap tempo, which blinks as brightly as Rust says while
// playing (beats bright, subdivisions dim); then Start, and the Drums and
// Metronome switches - either can play alone. How loud the drums are is
// the phone's volume.
import { useHold } from "../composables/useHold";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ToggleButton from "../ui/ToggleButton.vue";

defineProps<{ blink: number }>();
const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const hold = useHold();

function nudge(by: number) {
  return hold(() => send({ type: "nudgeBpm", by }));
}

const state = (on: boolean) => (on ? `● ${t.on}` : `○ ${t.off}`);
</script>

<template>
  <div class="dashboard">
    <div class="line">
      <button class="step" :aria-label="t.muchLess" v-bind="nudge(-5)">−5</button>
      <button class="step" :aria-label="t.less" v-bind="nudge(-1)">−</button>
      <span class="bpm">
        <span class="number">{{ Math.round(s.bpm) }}</span>
        <span class="caption">{{ t.bpm }}</span>
      </span>
      <button class="step" :aria-label="t.more" v-bind="nudge(1)">+</button>
      <button class="step" :aria-label="t.muchMore" v-bind="nudge(5)">+5</button>
      <button class="tap" :style="{ '--blink': blink }" @click="send({ type: 'tap' })">
        {{ t.tapTempo }}
      </button>
    </div>
    <div class="line">
      <button class="start" :class="{ playing: s.playing }" @click="send({ type: 'startStop' })">
        {{ s.playing ? `■ ${t.stop}` : `▶ ${t.start}` }}
      </button>
      <ToggleButton
        class="switch"
        :style="{ '--switch': 'var(--drums)' }"
        :on="s.mixer.drumsOn"
        @toggle="send({ type: 'drums' })"
      >
        <span>{{ t.drums }}</span>
        <span class="state">{{ state(s.mixer.drumsOn) }}</span>
      </ToggleButton>
      <ToggleButton
        class="switch"
        :style="{ '--switch': 'var(--on)' }"
        :on="s.metronome"
        @toggle="send({ type: 'metronome' })"
      >
        <span>{{ t.metronome }}</span>
        <span class="state">{{ state(s.metronome) }}</span>
      </ToggleButton>
    </div>
  </div>
</template>

<style scoped>
.dashboard {
  flex: none;
  display: flex;
  flex-direction: column;
  gap: 8px;
  /* As much under Start as beside it. */
  padding: 8px 10px 10px;
  background: var(--sunk-deep);
  border-top: 1px solid var(--line);
}

.line {
  display: flex;
  align-items: center;
  gap: 6px;
}

/* A held finger repeats; a drag is a scroll, which ends the hold. */
.step {
  width: 44px;
  min-height: 44px;
  padding: 0;
  font-size: 17px;
  touch-action: manipulation;
}

.bpm {
  width: 52px;
  display: flex;
  flex-direction: column;
  align-items: center;
  line-height: 1.05;
}

.number {
  font-family: ui-monospace, monospace;
  font-size: 24px;
}

.bpm .caption {
  font-size: 11px;
}

.tap {
  position: relative;
  isolation: isolate;
  flex: 1;
  min-height: 44px;
  padding: 0 4px;
  font-size: 14px;
  line-height: 1.1;
  box-shadow: 0 0 calc(var(--blink, 0) * 14px)
    color-mix(in srgb, var(--on) calc(var(--blink, 0) * 80%), transparent);
}

/* The blink: the metronome's amber over the button, under its label. */
.tap::before {
  content: "";
  position: absolute;
  inset: 0;
  border-radius: inherit;
  background: var(--on);
  opacity: calc(var(--blink, 0) * 0.55);
  pointer-events: none;
  z-index: -1;
}

.start {
  flex: 1;
  min-height: 52px;
  font-size: 20px;
  font-weight: 700;
  background: var(--start);
  color: white;
}

.start.playing {
  background: var(--stop);
}

/* On: ringed and tinted in its colour; off, plain. */
.switch {
  width: 100px;
  min-height: 52px;
  padding: 0 4px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  line-height: 1.15;
  border: 2px solid transparent;
}

.switch.on {
  border-color: var(--switch);
  background: color-mix(in srgb, var(--switch) 18%, var(--button));
  color: var(--text);
}

.state {
  font-size: 12px;
  color: var(--muted);
}

.switch.on .state {
  color: var(--switch);
}
</style>
