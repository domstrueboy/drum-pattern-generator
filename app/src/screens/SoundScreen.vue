<script setup lang="ts">
// Sound: the kit, every drum at once, switchable while playing - a preset
// or a kit of your own. This kit: a saved one's name, Copy (as a new kit
// of your own), Delete and its fill; a drum's file is loaded in its
// menu. A preset whose files changed is marked, until Restore.
import { computed, ref, watch } from "vue";
import { useConfirm } from "../composables/useConfirm";
import { PRESETS } from "../domain/parts";
import type { KitEntry, Preset } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import Field from "../ui/Field.vue";
import Frame from "../ui/Frame.vue";
import NameField from "../ui/NameField.vue";
import KitErrorLine from "../sheets/KitErrorLine.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();

/** The saved kit playing, if one is. */
const saved = computed(() => {
  const kit = s.value.kit;
  return "saved" in kit ? (s.value.kits.find((k) => k.id === kit.saved) ?? null) : null;
});

/** The preset playing, if one is. */
const preset = computed(() => ("preset" in s.value.kit ? s.value.kit.preset : null));

/** A preset's name, `Rock *` once edited. */
const presetName = (p: Preset) =>
  s.value.editedPresets.includes(p) ? `${t.presets[p]} *` : t.presets[p];

// Restore takes two presses: every preset's files go at once.
const { armed: restoreArmed, press: restorePress } = useConfirm(() => send({ type: "restorePresets" }));

// The name is typed here and sent with Rename; another kit, or a new
// name, brings its own. Watched by value: every snapshot brings a new
// kit object, and the typing would go with it.
const typed = ref(saved.value?.name ?? "");
watch(
  [() => saved.value?.id, () => saved.value?.name],
  () => (typed.value = saved.value?.name ?? ""),
);
const renamable = () =>
  !!saved.value && typed.value.trim() !== "" && typed.value.trim() !== saved.value.name;
function rename() {
  if (saved.value && renamable())
    send({ type: "renameKit", id: saved.value.id, name: typed.value });
}

// Delete takes two presses: the copied files go with the kit.
const { armed: deleteArmed, press: deletePress } = useConfirm((id) => send({ type: "deleteKit", id }));

/** The copy's name: the kit's own, numbered - `Rock 2`, the next number free. */
function copyName(): string {
  const name = preset.value ? t.presets[preset.value] : (saved.value?.name ?? "");
  const base = name.replace(/ \d+$/, "");
  const taken = new Set(s.value.kits.map((k) => k.name));
  let n = 2;
  while (taken.has(`${base} ${n}`)) n++;
  return `${base} ${n}`;
}
</script>

<template>
  <Field :caption="t.kits">
    <ChoiceRow
      :options="PRESETS"
      :value="preset"
      :label="presetName"
      :columns="3"
      @choose="(p) => send({ type: 'soundPreset', preset: p })"
    />
    <button
      v-if="s.editedPresets.length"
      :class="{ on: restoreArmed === 0 }"
      @click="restorePress(0)"
    >
      {{ restoreArmed === 0 ? t.restoreSure : t.restorePresets }}
    </button>
  </Field>

  <Field v-if="s.kits.length" :caption="t.myKits">
    <ChoiceRow
      :options="s.kits"
      :value="saved"
      :label="(k: KitEntry) => k.name"
      :key-of="(k: KitEntry) => String(k.id)"
      :columns="3"
      @choose="(k) => send({ type: 'soundKit', id: k.id })"
    />
  </Field>

  <Frame>
    <div class="head">
      <span class="caption">{{ t.thisKit }}</span>
      <span v-if="preset" class="kit-name">{{ presetName(preset) }}</span>
    </div>

    <NameField v-if="saved" id="kit-name" v-model="typed" bare :caption="t.name" @submit="rename">
      <button :disabled="!renamable()" @click="rename">{{ t.rename }}</button>
    </NameField>

    <div class="line">
      <button class="on copy" @click="send({ type: 'copyKit', name: copyName() })">
        + {{ t.copy }}
      </button>
      <button
        v-if="saved"
        class="delete"
        :class="{ on: deleteArmed === saved.id }"
        @click="deletePress(saved.id)"
      >
        {{ deleteArmed === saved.id ? t.deleteSure : t.delete }}
      </button>
    </div>

    <Field v-if="saved" :caption="t.fill">
      <ChoiceRow
        :options="PRESETS"
        :value="s.files.fill"
        :label="(p) => t.presets[p]"
        :columns="5"
        dense
        @choose="(p) => send({ type: 'kitFill', preset: p })"
      />
    </Field>

    <span class="hint">{{ t.filesHint }}</span>
  </Frame>

  <KitErrorLine :error="s.kitError" />
</template>

<style scoped>
.head {
  display: flex;
  align-items: baseline;
  gap: 8px;
}

.caption,
.hint {
  font-size: 13px;
}

.hint {
  color: var(--muted);
}

.kit-name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-weight: 600;
}

.line {
  display: flex;
  gap: 6px;
}

.copy {
  flex: 2;
}

.delete {
  flex: 1;
}
</style>
