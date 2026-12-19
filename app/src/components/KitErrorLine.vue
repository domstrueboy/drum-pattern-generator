<script setup lang="ts">
// Why the last kit command failed, in the screen's language.
import { computed } from "vue";
import { label } from "../domain/parts";
import type { KitError } from "../domain/session";
import { useLabels } from "../labels";
import ErrorLine from "../ui/ErrorLine.vue";

const props = defineProps<{ error: KitError | null }>();
const t = useLabels();
const text = computed(() => {
  const e = props.error;
  if (!e) return null;
  switch (e.kind) {
    case "load":
      return t.kitErrors.load(label(t, e.instrument), e.detail);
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
  <ErrorLine :text="text" />
</template>
