<script setup lang="ts">
// Why a command failed, already worded; nothing while there's no error.
defineProps<{ text: string | null }>();
</script>

<template>
  <p v-if="text" class="error-line" role="alert">{{ text }}</p>
</template>

<style scoped>
.error-line {
  margin: 0;
  padding: 8px;
  border-radius: var(--panel-radius);
  background: var(--error);
  color: white;
  font-size: 14px;
}
</style>
