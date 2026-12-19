<script setup lang="ts">
// Grooves: the saved groove open, whether it changed since, and Save over
// it; save the groove playing as a new one; open a saved one - it plays
// at once if playing - or delete it. A saved groove keeps the pattern and
// the tempo, not the kit, mixer or metronome.
import { computed, ref } from "vue";
import { useConfirm } from "../composables/useConfirm";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ErrorLine from "../ui/ErrorLine.vue";
import Field from "../ui/Field.vue";
import Frame from "../ui/Frame.vue";
import NameField from "../ui/NameField.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();

/** The saved groove open, with its name, if one is. */
const open = computed(() => {
  const o = s.value.openGroove;
  const entry = o && s.value.grooves.find((g) => g.id === o.id);
  return o && entry ? { ...o, name: entry.name } : null;
});

/** Newest first: ids only grow. */
const newestFirst = computed(() => [...s.value.grooves].reverse());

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
  <Frame v-if="open" color="var(--on)">
    <div class="head">
      <span class="caption">{{ t.openNow }}</span>
      <span v-if="open.changed" class="changed">{{ t.changedSinceSaved }}</span>
    </div>
    <div class="line">
      <span class="open-name">{{ open.name }}</span>
      <button
        class="on"
        :disabled="!open.changed"
        @click="send({ type: 'saveGrooveOver', id: open.id })"
      >
        {{ t.saveOver }}
      </button>
    </div>
  </Frame>

  <NameField id="groove-name" v-model="name" :caption="t.saveAsNew" @submit="save">
    <button class="on" :disabled="!name.trim()" @click="save">{{ t.save }}</button>
  </NameField>

  <ErrorLine :text="error" />

  <Field v-if="s.grooves.length" :caption="t.myGrooves">
    <div v-for="g in newestFirst" :key="g.id" class="line">
      <button
        class="groove-name"
        :class="{ chosen: g.id === open?.id }"
        :title="t.open"
        @click="send({ type: 'openGroove', id: g.id })"
      >
        <span class="text">{{ g.name }}</span>
        <span v-if="g.id === open?.id" class="mark">{{ t.openMark }}</span>
      </button>
      <button
        :class="{ on: armed === g.id, square: armed !== g.id }"
        :aria-label="t.delete"
        :title="t.delete"
        @click="press(g.id)"
      >
        {{ armed === g.id ? t.deleteSure : "✕" }}
      </button>
    </div>
  </Field>
</template>

<style scoped>
.head {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  gap: 8px;
}

.caption {
  font-size: 13px;
}

.changed {
  font-size: 13px;
  color: var(--on);
}

.line {
  display: flex;
  align-items: center;
  gap: 6px;
}

.open-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 20px;
  font-weight: 700;
}

.groove-name {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 8px;
  text-align: left;
}

.text {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mark {
  flex: none;
  font-size: 12px;
  opacity: 0.75;
}

.square {
  width: 44px;
  padding: 0;
}
</style>
