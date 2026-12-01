<script setup lang="ts">
// Grooves: save the groove playing under a name, open a saved one - it
// plays at once if playing - or delete it. A saved groove keeps the
// pattern and the tempo, not the kit, mixer or metronome.
import { computed, ref } from "vue";
import { useLabels } from "../labels";
import type { SessionState } from "../session";
import { useSession } from "../useSession";
import MenuPanel from "./MenuPanel.vue";

const props = defineProps<{ s: SessionState }>();
const { send, state } = useSession();
const t = useLabels();

// The name is typed here and sent with Save; a save that worked clears it.
const name = ref("");
async function save() {
  await send({ type: "saveGroove", name: name.value });
  if (!state.value?.groovesError) name.value = "";
}

// Delete takes two presses.
const sure = ref<number | null>(null);
function remove(id: number) {
  if (sure.value === id) {
    sure.value = null;
    send({ type: "deleteGroove", id });
  } else {
    sure.value = id;
  }
}

const error = computed(() => {
  const e = props.s.groovesError;
  if (!e) return null;
  return e.kind === "noName" ? t.groovesErrors.noName : t.groovesErrors.storage(e.detail);
});
</script>

<template>
  <MenuPanel :title="t.grooves">
    <div class="field">
      <label class="caption" for="groove-name">{{ t.name }}</label>
      <div class="save">
        <input
          id="groove-name"
          v-model="name"
          maxlength="40"
          autocomplete="off"
          @keydown.enter="name.trim() && save()"
        />
        <button class="on" :disabled="!name.trim()" @click="save">{{ t.save }}</button>
      </div>
    </div>

    <p v-if="error" class="error-line" role="alert">{{ error }}</p>

    <div v-if="s.grooves.length" class="field">
      <span class="caption">{{ t.myGrooves }}</span>
      <div v-for="g in s.grooves" :key="g.id" class="groove">
        <button class="groove-name" :title="t.open" @click="send({ type: 'openGroove', id: g.id })">
          {{ g.name }}
        </button>
        <button :class="{ on: sure === g.id }" @click="remove(g.id)">
          {{ sure === g.id ? t.deleteSure : t.delete }}
        </button>
      </div>
    </div>
  </MenuPanel>
</template>

<style scoped>
.save,
.groove {
  display: flex;
  gap: 6px;
}

input {
  flex: 1;
  min-width: 0;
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

.groove-name {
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

.error-line {
  margin: 0;
  padding: 8px;
  border-radius: 6px;
  background: rgb(127, 29, 29);
  color: white;
  font-size: 14px;
}
</style>
