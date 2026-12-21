<script setup lang="ts">
// Settings that belong together, as Density with the Random it shapes:
// a thin border in the part's colour.
withDefaults(defineProps<{ color?: string }>(), { color: "var(--muted)" });
</script>

<template>
  <div class="frame" :style="{ '--frame': color }">
    <slot />
  </div>
</template>

<style scoped>
.frame {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 6px 8px;
  border: 1px solid color-mix(in srgb, var(--frame) 45%, transparent);
  border-radius: 8px;
}
</style>
