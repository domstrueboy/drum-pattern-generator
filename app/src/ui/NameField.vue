<script setup lang="ts">
// A name to save under: its label, the field, and what goes beside it -
// Grooves puts Save there. Enter, with a name typed, sends `submit`.
import { useLabels } from "../labels";

defineProps<{ id: string }>();
const name = defineModel<string>({ required: true });
const emit = defineEmits<{ submit: [] }>();
const t = useLabels();
</script>

<template>
  <div class="field">
    <label class="caption" :for="id">{{ t.name }}</label>
    <div class="line">
      <input
        :id="id"
        v-model="name"
        type="text"
        maxlength="40"
        autocomplete="off"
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
