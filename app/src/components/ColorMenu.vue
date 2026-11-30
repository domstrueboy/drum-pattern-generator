<script setup lang="ts">
// The Color menu: the background, white through pastels to black, on a
// fader whose track shows the whole way. The screen follows as it moves;
// Texture joins it in 7d2.
import { useLabels } from "../labels";
import { TRACK } from "../look";
import type { SessionState } from "../session";
import { useSession } from "../useSession";
import MenuPanel from "./MenuPanel.vue";

defineProps<{ s: SessionState }>();
const { send } = useSession();
const t = useLabels();

function input(event: Event) {
  send({ type: "background", position: Number((event.target as HTMLInputElement).value) });
}
</script>

<template>
  <MenuPanel :title="t.color">
    <div class="field">
      <span class="caption">{{ t.background }}</span>
      <input
        class="path"
        type="range"
        min="0"
        max="1"
        step="0.005"
        :value="s.background"
        :aria-label="t.background"
        :style="{ '--track': TRACK }"
        @input="input"
      />
    </div>
  </MenuPanel>
</template>

<style scoped>
.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

/* The track is the path itself; the thumb a ring that shows any colour. */
.path {
  -webkit-appearance: none;
  appearance: none;
  width: 100%;
  height: 40px;
  margin: 0;
  background: transparent;
}

.path::-webkit-slider-runnable-track {
  height: 16px;
  border-radius: 8px;
  background: var(--track);
  box-shadow: inset 0 0 0 1px var(--line);
}

.path::-webkit-slider-thumb {
  -webkit-appearance: none;
  width: 28px;
  height: 28px;
  margin-top: -6px;
  border-radius: 50%;
  background: var(--bg);
  border: 3px solid var(--text);
  box-shadow: 0 0 0 2px var(--bg);
}

.path::-moz-range-track {
  height: 16px;
  border-radius: 8px;
  background: var(--track);
}

.path::-moz-range-thumb {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  background: var(--bg);
  border: 3px solid var(--text);
}
</style>
