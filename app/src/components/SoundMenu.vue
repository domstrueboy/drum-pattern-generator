<script setup lang="ts">
// Sound: the kit, every instrument at once, switchable while playing - a
// preset or a kit of your own. New kit and Edit open the editor here.
import { ref } from "vue";
import { useLabels } from "../labels";
import type { Preset, SessionState } from "../session";
import { useSession } from "../useSession";
import KitEditor from "./KitEditor.vue";
import KitErrorLine from "./KitErrorLine.vue";
import MenuPanel from "./MenuPanel.vue";

defineProps<{ s: SessionState }>();
const { send } = useSession();
const t = useLabels();
const presets: Preset[] = ["rock", "hipHop", "electro", "jazz", "metal"];

// Delete takes two presses: the copied files go with the kit.
const sure = ref<number | null>(null);
function remove(id: number) {
  if (sure.value === id) {
    sure.value = null;
    send({ type: "deleteKit", id });
  } else {
    sure.value = id;
  }
}
</script>

<template>
  <MenuPanel :title="t.sound">
    <KitEditor v-if="s.editor" :editor="s.editor" :error="s.kitError" />
    <template v-else>
      <div class="field">
        <span class="caption">{{ t.kits }}</span>
        <div class="options">
          <button
            v-for="p in presets"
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
        <div v-for="k in s.kits" :key="k.id" class="kit">
          <button
            class="kit-name"
            :class="{ selected: 'saved' in s.kit && s.kit.saved === k.id }"
            @click="send({ type: 'soundKit', id: k.id })"
          >
            {{ k.name }}
          </button>
          <button @click="send({ type: 'editKit', id: k.id })">{{ t.edit }}</button>
          <button :class="{ on: sure === k.id }" @click="remove(k.id)">
            {{ sure === k.id ? t.deleteSure : t.delete }}
          </button>
        </div>
      </div>

      <KitErrorLine :error="s.kitError" />

      <div class="options">
        <button @click="send({ type: 'newKit' })">+ {{ t.newKit }}</button>
      </div>
    </template>
  </MenuPanel>
</template>

<style scoped>
.kit {
  display: flex;
  gap: 6px;
}

.kit-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: left;
}
</style>
