<script setup lang="ts">
// Sound: the kit, every instrument at once, switchable while playing - a
// preset or a kit of your own. Copy saves the kit playing as a new kit of
// your own; a saved kit playing shows its files, changed in place.
import { computed } from "vue";
import { PRESETS } from "../instruments";
import { useLabels } from "../labels";
import type { SessionState } from "../session";
import { useSession } from "../useSession";
import KitErrorLine from "./KitErrorLine.vue";
import KitFiles from "./KitFiles.vue";
import MenuPanel from "./MenuPanel.vue";

const props = defineProps<{ s: SessionState }>();
const { send } = useSession();
const t = useLabels();

/** The saved kit playing, if one is. */
const saved = computed(() => {
  const kit = props.s.kit;
  return "saved" in kit ? props.s.kits.find((k) => k.id === kit.saved) : undefined;
});

/** The copy's name: the kit's own, numbered - `Rock 2`, the next number free. */
function copyName(): string {
  const kit = props.s.kit;
  const name = "preset" in kit ? t.presets[kit.preset] : (saved.value?.name ?? "");
  const base = name.replace(/ \d+$/, "");
  const taken = new Set(props.s.kits.map((k) => k.name));
  let n = 2;
  while (taken.has(`${base} ${n}`)) n++;
  return `${base} ${n}`;
}
</script>

<template>
  <MenuPanel :title="t.sound">
    <div class="field">
      <span class="caption">{{ t.kits }}</span>
      <div class="options">
        <button
          v-for="p in PRESETS"
          :key="p"
          :class="{ selected: 'preset' in s.kit && s.kit.preset === p }"
          @click="send({ type: 'soundPreset', preset: p })"
        >
          {{ t.presets[p] }}
        </button>
      </div>
    </div>

    <div v-if="s.kits.length" class="field">
      <span class="caption">{{ t.myKits }}</span>
      <button
        v-for="k in s.kits"
        :key="k.id"
        class="kit-name"
        :class="{ selected: saved?.id === k.id }"
        @click="send({ type: 'soundKit', id: k.id })"
      >
        {{ k.name }}
      </button>
    </div>

    <KitFiles v-if="saved && s.files" :id="saved.id" :name="saved.name" :files="s.files" />

    <KitErrorLine :error="s.kitError" />

    <div class="options">
      <button @click="send({ type: 'copyKit', name: copyName() })">+ {{ t.copy }}</button>
    </div>
  </MenuPanel>
</template>

<style scoped>
.kit-name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: left;
}
</style>
