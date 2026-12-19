<script setup lang="ts">
// Where the crash plays: never, once at the start, or every 4, 8 or 16
// bars of playback - one choice over two rows.
import { computed } from "vue";
import type { Crash } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import Field from "../ui/Field.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const plays: ("never" | "once")[] = ["never", "once"];
const periods = [4, 8, 16];

const playing = computed(() => (typeof s.value.crash === "string" ? s.value.crash : null));
const every = computed(() => (typeof s.value.crash === "string" ? null : s.value.crash.every));

function choose(rule: Crash) {
  send({ type: "crash", rule });
}
</script>

<template>
  <Field :caption="t.crashPlays">
    <ChoiceRow
      :options="plays"
      :value="playing"
      :label="(rule) => (rule === 'never' ? t.crashNever : t.crashOnce)"
      @choose="choose"
    />
  </Field>
  <div class="every">
    <span class="caption">{{ t.crashEveryCaption }}</span>
    <ChoiceRow
      :options="periods"
      :value="every"
      :label="t.crashPeriod"
      @choose="(bars) => choose({ every: bars })"
    />
  </div>
</template>

<style scoped>
.every {
  display: flex;
  align-items: center;
  gap: 8px;
}

.caption {
  min-width: 44px;
  font-size: 13px;
}
</style>
