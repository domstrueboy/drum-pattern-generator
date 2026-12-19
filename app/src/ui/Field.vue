<script setup lang="ts">
// A setting and its caption above it. `as="label"` makes the caption name
// the control inside, as a slider's.
withDefaults(defineProps<{ caption?: string; as?: "div" | "label" }>(), { as: "div" });
</script>

<template>
  <component :is="as" class="field">
    <span v-if="caption" class="caption">{{ caption }}</span>
    <slot />
  </component>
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
</style>
