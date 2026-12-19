<script setup lang="ts">
// A range between its caption and its value. It says where it was moved,
// as it moves (`slide`) and where it was let go (`change`); the parent
// sends whichever it needs.
withDefaults(
  defineProps<{
    value: number;
    min: number;
    max: number;
    step?: number | "any";
    caption: string;
    /** The value as it reads: "75%". */
    readout: string;
    color?: string;
  }>(),
  { step: "any", color: "var(--muted)" },
);
const emit = defineEmits<{ slide: [value: number]; change: [value: number] }>();

const at = (event: Event) => Number((event.target as HTMLInputElement).value);
</script>

<template>
  <label class="slider">
    <span class="caption">{{ caption }}</span>
    <input
      type="range"
      :min="min"
      :max="max"
      :step="step"
      :value="value"
      :style="{ accentColor: color }"
      @input="emit('slide', at($event))"
      @change="emit('change', at($event))"
    />
    <span class="caption readout">{{ readout }}</span>
  </label>
</template>

<style scoped>
.slider {
  display: flex;
  align-items: center;
  gap: 8px;
}

.caption {
  min-width: 64px;
  font-size: 13px;
}

input {
  flex: 1;
  min-width: 0;
  height: 40px;
  margin: 0;
}

.readout {
  min-width: 36px;
  text-align: right;
}
</style>
