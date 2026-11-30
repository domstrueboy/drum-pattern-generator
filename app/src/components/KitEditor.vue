<script setup lang="ts">
// The kit editor: a file for any instrument, a preset for the rest, a
// name. Only the snare has ghost notes, so only it offers a ghost file. A
// picked file plays at once; Cancel goes back to the kit from before.
import { ref, watch } from "vue";
import { useLabels } from "../labels";
import type { EditorState, Instrument, KitError, Layer, Preset } from "../session";
import { useSession } from "../useSession";
import KitErrorLine from "./KitErrorLine.vue";
import { instrumentColor, instrumentLabel } from "./kitLabels";

const props = defineProps<{ editor: EditorState; error: KitError | null }>();
const { send, pickSample } = useSession();
const t = useLabels();
const instruments: Instrument[] = ["hiHat", "snare", "kick", "crash"];
/** The files an instrument takes: a ghost only where the groove plays ghost notes. */
const layers = (i: Instrument): Layer[] => (i === "snare" ? ["normal", "ghost"] : ["normal"]);
const presets: Preset[] = ["rock", "hipHop", "electro", "jazz", "metal"];

// The name is typed here and sent with Save; a kit opened afresh brings its own.
const name = ref(props.editor.name);
watch(
  () => props.editor.editing,
  () => (name.value = props.editor.name),
);
</script>

<template>
  <div class="field">
    <label class="caption" for="kit-name">{{ t.kitName }}</label>
    <input id="kit-name" v-model="name" maxlength="40" autocomplete="off" />
  </div>

  <div v-for="i in instruments" :key="i" class="instrument">
    <span class="name" :style="{ color: instrumentColor(i) }">{{ instrumentLabel(t, i) }}</span>
    <div v-for="layer in layers(i)" :key="layer" class="file">
      <span class="layer">{{ layer === "normal" ? t.normalSample : t.ghostSample }}</span>
      <button
        class="pick"
        :disabled="layer === 'ghost' && !editor[i].normal"
        @click="pickSample(i, layer)"
      >
        {{ editor[i][layer] ?? t.pickFile }}
      </button>
      <button
        v-if="editor[i][layer]"
        :aria-label="t.removeFile"
        :title="t.removeFile"
        @click="send({ type: 'clearSample', instrument: i, layer })"
      >
        ✕
      </button>
    </div>
  </div>

  <div class="field">
    <span class="caption">{{ t.fill }}</span>
    <div class="options">
      <button
        v-for="p in presets"
        :key="p"
        :class="{ selected: editor.fill === p }"
        @click="send({ type: 'kitFill', preset: p })"
      >
        {{ t.presets[p] }}
      </button>
    </div>
  </div>

  <KitErrorLine :error="error" />

  <div class="options">
    <button class="on" :disabled="!name.trim()" @click="send({ type: 'saveKit', name })">
      {{ t.save }}
    </button>
    <button @click="send({ type: 'cancelKit' })">{{ t.cancel }}</button>
  </div>
</template>

<style scoped>
input {
  min-height: 40px;
  padding: 0 10px;
  border: none;
  border-radius: 6px;
  background: var(--button);
  color: var(--text);
  font: inherit;
  /* 16 px keeps the phone from zooming in on focus. */
  font-size: 16px;
  user-select: text;
}

.instrument {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.name {
  font-size: 13px;
  font-weight: 600;
}

.file {
  display: flex;
  align-items: center;
  gap: 6px;
}

.layer {
  width: 64px;
  flex: none;
  font-size: 13px;
  color: var(--muted);
}

.pick {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: left;
}

button:disabled {
  opacity: 0.4;
}
</style>
