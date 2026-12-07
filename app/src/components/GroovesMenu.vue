<script setup lang="ts">
// Grooves: save the groove playing under a name, open a saved one - it
// plays at once if playing - or delete it. A saved groove keeps the
// pattern and the tempo, not the kit, mixer or metronome.
import { computed, ref } from "vue";
import { useLabels } from "../labels";
import type { SessionState } from "../session";
import { useConfirm } from "../useConfirm";
import { useSession } from "../useSession";
import ErrorLine from "./ErrorLine.vue";
import MenuPanel from "./MenuPanel.vue";
import NameField from "./NameField.vue";

const props = defineProps<{ s: SessionState }>();
const { send, state } = useSession();
const t = useLabels();

// The name is typed here and sent with Save; a save that worked clears it.
const name = ref("");
async function save() {
  await send({ type: "saveGroove", name: name.value });
  if (!state.value?.session?.groovesError) name.value = "";
}

// Delete takes two presses.
const { armed, press } = useConfirm((id) => send({ type: "deleteGroove", id }));

const error = computed(() => {
  const e = props.s.groovesError;
  if (!e) return null;
  return e.kind === "noName" ? t.groovesErrors.noName : t.groovesErrors.storage(e.detail);
});
</script>

<template>
  <MenuPanel :title="t.grooves">
    <NameField id="groove-name" v-model="name" @submit="save">
      <button class="on" :disabled="!name.trim()" @click="save">{{ t.save }}</button>
    </NameField>

    <ErrorLine :text="error" />

    <div v-if="s.grooves.length" class="field">
      <span class="caption">{{ t.myGrooves }}</span>
      <div v-for="g in s.grooves" :key="g.id" class="groove">
        <button class="groove-name" :title="t.open" @click="send({ type: 'openGroove', id: g.id })">
          {{ g.name }}
        </button>
        <button :class="{ on: armed === g.id }" @click="press(g.id)">
          {{ armed === g.id ? t.deleteSure : t.delete }}
        </button>
      </div>
    </div>
  </MenuPanel>
</template>

<style scoped>
.groove {
  display: flex;
  gap: 6px;
}

.groove-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: left;
}
</style>
