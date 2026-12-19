<script setup lang="ts">
// A name to type: its caption, the field, and what goes beside it -
// Save, Rename. `bare` leaves the caption to the frame around it, and
// to screen readers. Enter, with a name typed, sends `submit`.
import { useLabels } from "../labels";

const props = defineProps<{ id: string; caption?: string; bare?: boolean }>();
const name = defineModel<string>({ required: true });
const emit = defineEmits<{ submit: [] }>();
const t = useLabels();
const caption = () => props.caption ?? t.name;
</script>

<template>
  <div class="field">
    <label v-if="!bare" class="caption" :for="id">{{ caption() }}</label>
    <div class="line">
      <input
        :id="id"
        v-model="name"
        type="text"
        maxlength="40"
        autocomplete="off"
        :placeholder="t.name"
        :aria-label="bare ? caption() : undefined"
        @keydown.enter="name.trim() && emit('submit')"
      />
      <slot />
    </div>
  </div>
</template>

<style scoped>
.field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.caption {
  font-size: 13px;
}

.line {
  display: flex;
  gap: 6px;
}

input {
  flex: 1;
  min-width: 0;
}
</style>
