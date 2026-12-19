<script setup lang="ts">
// A button that's on or off: lit in its tone while on. It says it was
// pressed; the parent decides what that does.
withDefaults(defineProps<{ on: boolean; tone?: "on" | "chosen" | "stop" }>(), { tone: "on" });
const emit = defineEmits<{ toggle: [] }>();
</script>

<template>
  <button :class="{ [tone]: on }" :aria-pressed="on" @click="emit('toggle')">
    <slot />
  </button>
</template>
