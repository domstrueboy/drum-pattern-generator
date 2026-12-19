<script setup lang="ts">
// One count of a part - extra accents, ghost notes, kicks - in one line:
// its name (with how hard Generate has got, where it gets harder), − n +,
// then Generate. It says what was pressed; the parent sends.
import { useLabels } from "../labels";
import Stepper from "./Stepper.vue";

defineProps<{
  name: string;
  /** Generate's difficulty, "2/4"; none where it doesn't get harder. */
  level?: string | null;
  value: number;
  low?: number;
  min: number;
  max: number;
}>();
const emit = defineEmits<{ change: [count: number]; generate: [] }>();
const t = useLabels();
</script>

<template>
  <div class="count-row">
    <div class="name">
      <span>{{ name }}</span>
      <span v-if="level" class="caption">{{ t.difficulty }} {{ level }}</span>
    </div>
    <Stepper
      :value="value"
      :low="low"
      :min="min"
      :max="max"
      :label="name"
      @change="(count) => emit('change', count)"
    />
    <button class="generate" :disabled="value === 0" @click="emit('generate')">
      {{ t.generate }}
    </button>
  </div>
</template>

<style scoped>
.count-row {
  display: flex;
  align-items: center;
  gap: 6px;
}

.name {
  width: 104px;
  flex: none;
  display: flex;
  flex-direction: column;
  line-height: 1.2;
  font-weight: 600;
}

.name .caption {
  font-size: 12px;
  font-weight: 400;
}

/* "Сгенерировать" is the longest, and fits a 360 px phone at 14 px. */
.generate {
  flex: 1;
  min-width: 0;
  padding: 0 3px;
  font-size: 14px;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
</style>
