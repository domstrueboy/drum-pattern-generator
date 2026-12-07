<script setup lang="ts">
// The saved kit playing: its name, a file for any drum, the preset for
// the rest. Only the snare has ghost notes, so only it offers a ghost
// file. Every change plays and is kept at once.
import { ref, watch } from "vue";
import { INSTRUMENTS, PRESETS, color, label } from "../instruments";
import { useLabels } from "../labels";
import type { FilesView, Instrument, Layer } from "../session";
import { useConfirm } from "../useConfirm";
import { useSession } from "../useSession";
import NameField from "./NameField.vue";

const props = defineProps<{ id: number; name: string; files: FilesView }>();
const { send, pickSample } = useSession();
const t = useLabels();
/** The files an instrument takes: a ghost only where the groove plays ghost notes. */
const layers = (i: Instrument): Layer[] => (i === "snare" ? ["normal", "ghost"] : ["normal"]);

// The name is typed here and sent with Rename; another kit brings its own.
const typed = ref(props.name);
watch(
  () => [props.id, props.name],
  () => (typed.value = props.name),
);
const renamable = () => typed.value.trim() !== "" && typed.value.trim() !== props.name;
function rename() {
  if (renamable()) send({ type: "renameKit", id: props.id, name: typed.value });
}

// Delete takes two presses: the copied files go with the kit.
const { armed, press } = useConfirm((id) => send({ type: "deleteKit", id }));
</script>

<template>
  <NameField id="kit-name" v-model="typed" @submit="rename">
    <button :disabled="!renamable()" @click="rename">{{ t.rename }}</button>
  </NameField>

  <div v-for="i in INSTRUMENTS" :key="i" class="instrument">
    <span class="name" :style="{ color: color(i) }">{{ label(t, i) }}</span>
    <div v-for="layer in layers(i)" :key="layer" class="file">
      <span class="layer">{{ layer === "normal" ? t.normalSample : t.ghostSample }}</span>
      <button
        class="pick"
        :disabled="layer === 'ghost' && !files[i].normal"
        @click="pickSample(i, layer)"
      >
        {{ files[i][layer] ?? t.pickFile }}
      </button>
      <button
        v-if="files[i][layer]"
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
        v-for="p in PRESETS"
        :key="p"
        :class="{ selected: files.fill === p }"
        @click="send({ type: 'kitFill', preset: p })"
      >
        {{ t.presets[p] }}
      </button>
    </div>
  </div>

  <div class="options">
    <button :class="{ on: armed === id }" @click="press(id)">
      {{ armed === id ? t.deleteSure : t.delete }}
    </button>
  </div>
</template>

<style scoped>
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
</style>
