<script setup lang="ts">
// A drum's sound, at the top of its sheet: a load button for each file it
// takes (the snare's normal and ghost), naming the file playing, with ✕
// to go back to the fill's sound; then solo and mute where it has them.
import { color, layers, soloMute } from "../domain/parts";
import type { Instrument, Layer } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import LoadButton from "../ui/LoadButton.vue";
import ToggleButton from "../ui/ToggleButton.vue";

const props = defineProps<{ instrument: Instrument }>();
const s = useSessionState();
const { send, pickSample } = useSession();
const t = useLabels();

/** What a load button loads: the file, or which of the snare's two. */
function what(layer: Layer): string {
  if (layers(props.instrument).length === 1) return t.loadFile;
  return layer === "normal" ? t.normalSample : t.ghostSample;
}

/** The file playing, or the preset's sound where the kit has none. */
function file(layer: Layer): string {
  return s.value.files[props.instrument][layer] ?? t.presets[s.value.files.fill];
}
</script>

<template>
  <div class="sound-row">
    <template v-for="layer in layers(instrument)" :key="layer">
      <LoadButton
        :what="what(layer)"
        :file="file(layer)"
        :color="color(instrument)"
        :disabled="layer === 'ghost' && !s.files[instrument].normal"
        @pick="pickSample(instrument, layer)"
      />
      <button
        v-if="s.files[instrument][layer]"
        class="remove"
        :aria-label="t.removeFile"
        :title="t.removeFile"
        @click="send({ type: 'clearSample', instrument, layer })"
      >
        ✕
      </button>
    </template>
    <template v-if="soloMute(instrument)">
      <ToggleButton
        class="square"
        :on="s.mixer[instrument].solo"
        :aria-label="t.solo"
        :title="t.solo"
        @toggle="send({ type: 'solo', instrument })"
      >
        S
      </ToggleButton>
      <ToggleButton
        class="square"
        :on="s.mixer[instrument].mute"
        tone="stop"
        :aria-label="t.mute"
        :title="t.mute"
        @toggle="send({ type: 'mute', instrument })"
      >
        M
      </ToggleButton>
    </template>
  </div>
</template>

<style scoped>
.sound-row {
  display: flex;
  gap: 6px;
}

.remove {
  width: 40px;
  min-height: 44px;
  padding: 0;
  color: var(--muted);
}

.square {
  width: 44px;
  min-height: 44px;
}
</style>
