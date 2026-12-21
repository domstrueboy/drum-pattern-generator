<script setup lang="ts">
// A setting and its caption above it - or, `inline`, beside it, in the
// column a slider's caption takes. `as="label"` makes the caption name
// the control inside, as a slider's.
withDefaults(defineProps<{ caption?: string; as?: "div" | "label"; inline?: boolean }>(), {
  as: "div",
});
</script>

<template>
  <component :is="as" class="field" :class="{ inline }">
    <span v-if="caption" class="caption">{{ caption }}</span>
    <div v-if="inline" class="control"><slot /></div>
    <slot v-else />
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

.inline {
  flex-direction: row;
  align-items: center;
  gap: 8px;
}

.inline .caption {
  flex: none;
  width: var(--caption-width);
}

.control {
  flex: 1;
  min-width: 0;
}
</style>
