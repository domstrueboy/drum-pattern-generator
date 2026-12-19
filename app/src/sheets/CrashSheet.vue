<script setup lang="ts">
// Where the crash plays, in bars of playback: never, once at the start,
// or every квадрат (4 bars), 2 or 4 квадрата. A choice closes the sheet.
import type { Crash } from "../domain/session";
import { crashLabel } from "../labels";
import { useNav } from "../stores/useNav";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";

const s = useSessionState();
const { send } = useSession();
const { closeSheet } = useNav();
const choices: Crash[] = ["never", "once", { every: 4 }, { every: 8 }, { every: 16 }];

function key(rule: Crash): string {
  return typeof rule === "string" ? rule : `every-${rule.every}`;
}

function choose(rule: Crash) {
  send({ type: "crash", rule });
  closeSheet();
}
</script>

<template>
  <ChoiceRow
    :options="choices"
    :value="s.crash"
    :label="crashLabel"
    :key-of="key"
    column
    @choose="choose"
  />
</template>
