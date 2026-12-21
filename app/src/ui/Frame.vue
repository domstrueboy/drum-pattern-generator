<script setup lang="ts">
// Settings that belong together, as Density with the Random it shapes:
// a panel tinted in the part's colour.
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
  border-radius: var(--panel-radius);
  background: color-mix(in srgb, var(--frame) 12%, transparent);
}
</style>
