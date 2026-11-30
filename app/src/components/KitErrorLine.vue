<script setup lang="ts">
// Why the last kit command failed, in the screen's language.
import { computed } from "vue";
import { useLabels } from "../labels";
import type { KitError } from "../session";
import { instrumentLabel } from "./kitLabels";

const props = defineProps<{ error: KitError | null }>();
const t = useLabels();
const text = computed(() => {
  const e = props.error;
  if (!e) return null;
  switch (e.kind) {
    case "load":
      return t.kitErrors.load(instrumentLabel(t, e.instrument), e.detail);
    case "needsNormal":
      return t.kitErrors.needsNormal;
    case "noName":
      return t.kitErrors.noName;
    case "storage":
      return t.kitErrors.storage(e.detail);
  }
  return null;
});
</script>

<template>
  <p v-if="text" class="kit-error" role="alert">{{ text }}</p>
</template>

<style scoped>
.kit-error {
  margin: 0;
  padding: 8px;
  border-radius: 6px;
  background: rgb(127, 29, 29);
  color: white;
  font-size: 14px;
}
</style>
