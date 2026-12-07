<script setup lang="ts">
// Transport: Sound, Grooves and Settings on the left, each opening its
// menu; in the centre Tap tempo, Start/Stop, and under it the Drums and
// Metronome toggles - either can play alone; the Drums and Metronome
// faders right. While playing, Tap tempo blinks as brightly as Rust says:
// beats bright, subdivisions dim.
import { useLabels } from "../labels";
import type { SessionState } from "../session";
import { useMenu } from "../useMenu";
import { useSession } from "../useSession";
import LevelFader from "./LevelFader.vue";

defineProps<{ s: SessionState; blink: number }>();
const { send } = useSession();
const t = useLabels();
const { menu, open } = useMenu();
</script>

<template>
  <div class="row transport">
    <div class="menus">
      <button
        :class="{ selected: menu === 'sound' }"
        @click="open(menu === 'sound' ? null : 'sound')"
      >
        {{ t.sound }}
      </button>
      <button
        :class="{ selected: menu === 'grooves' }"
        @click="open(menu === 'grooves' ? null : 'grooves')"
      >
        {{ t.grooves }}
      </button>
      <button
        :class="{ selected: menu === 'settings' }"
        @click="open(menu === 'settings' ? null : 'settings')"
      >
        {{ t.settings }}
      </button>
    </div>
    <div class="centre">
      <button class="tap" :style="{ '--blink': blink }" @click="send({ type: 'tap' })">
        {{ t.tapTempo }}
      </button>
      <button
        class="start"
        :class="{ playing: s.playing }"
        @click="send({ type: 'startStop' })"
      >
        {{ s.playing ? `■ ${t.stop}` : `▶ ${t.start}` }}
      </button>
      <div class="toggles">
        <button :class="{ on: s.mixer.drumsOn }" @click="send({ type: 'drums' })">
          {{ t.drums }}
        </button>
        <button :class="{ on: s.metronome }" @click="send({ type: 'metronome' })">
          {{ t.metronome }}
        </button>
      </div>
    </div>
    <div class="faders">
      <label>
        <span class="caption">{{ t.drums }}</span>
        <LevelFader
          :value="s.mixer.drums"
          color="var(--drums)"
          :label="t.drums"
          @change="(position) => send({ type: 'fader', fader: 'drums', position })"
        />
      </label>
      <label>
        <span class="caption">{{ t.metronome }}</span>
        <LevelFader
          :value="s.mixer.metronome"
          color="var(--on)"
          :label="t.metronome"
          @change="(position) => send({ type: 'fader', fader: 'metronome', position })"
        />
      </label>
    </div>
  </div>
</template>

<style scoped>
.transport {
  flex-wrap: nowrap;
  align-items: stretch;
}

.menus,
.centre,
.faders {
  display: flex;
  flex-direction: column;
  gap: 4px;
  justify-content: center;
}

.menus button {
  font-size: 13px;
  padding: 0 8px;
}

.centre {
  flex: 1;
  align-items: center;
}

.tap {
  position: relative;
  isolation: isolate;
  width: 100%;
  max-width: 140px;
  font-size: 14px;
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
  width: 100%;
  max-width: 140px;
  height: 48px;
  font-size: 18px;
  font-weight: 600;
  background: var(--start);
  color: white;
}

.start.playing {
  background: var(--stop);
}

/* Half Start's width each: on is the metronome's amber, off grey. */
.toggles {
  display: flex;
  gap: 4px;
  width: 100%;
  max-width: 140px;
}

.toggles button {
  flex: 1;
  padding: 0 4px;
  font-size: 12px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.faders {
  width: 34%;
  max-width: 180px;
}

.faders label {
  display: flex;
  flex-direction: column;
}

.faders .caption {
  font-size: 11px;
  line-height: 1;
}
</style>
