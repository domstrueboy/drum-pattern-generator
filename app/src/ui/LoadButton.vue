<script setup lang="ts">
// Loads a sound into the kit: what it loads, and under it the file
// playing now. It says it was pressed; the parent opens the picker.
defineProps<{ what: string; file: string; color: string }>();
const emit = defineEmits<{ pick: [] }>();
</script>

<template>
  <button class="load" :style="{ color }" @click="emit('pick')">
    <span class="what">⤓ {{ what }}</span>
    <span class="file">{{ file }}</span>
  </button>
</template>

<style scoped>
.load {
  flex: 1;
  min-width: 0;
  min-height: 44px;
  padding: 2px 6px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  line-height: 1.15;
}

.what,
.file {
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.what {
  font-size: 13px;
}

.file {
  font-size: 11px;
  color: var(--muted);
}
</style>
