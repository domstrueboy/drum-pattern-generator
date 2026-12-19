<script setup lang="ts">
// Grooves: save the groove playing under a name, open a saved one - it
// plays at once if playing - or delete it. A saved groove keeps the
// pattern and the tempo, not the kit, mixer or metronome.
import { computed, ref } from "vue";
import { useConfirm } from "../composables/useConfirm";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ErrorLine from "../ui/ErrorLine.vue";
import Field from "../ui/Field.vue";
import NameField from "../ui/NameField.vue";
import MenuPanel from "./MenuPanel.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();

// The name is typed here and sent with Save; a save that worked clears it.
const name = ref("");
async function save() {
  await send({ type: "saveGroove", name: name.value });
  if (!s.value.groovesError) name.value = "";
}

// Delete takes two presses.
const { armed, press } = useConfirm((id) => send({ type: "deleteGroove", id }));

const error = computed(() => {
  const e = s.value.groovesError;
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

    <Field v-if="s.grooves.length" :caption="t.myGrooves">
      <div v-for="g in s.grooves" :key="g.id" class="groove">
        <button class="groove-name" :title="t.open" @click="send({ type: 'openGroove', id: g.id })">
          {{ g.name }}
        </button>
        <button :class="{ on: armed === g.id }" @click="press(g.id)">
          {{ armed === g.id ? t.deleteSure : t.delete }}
        </button>
      </div>
    </Field>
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
