<script setup lang="ts">
// Where the crash plays, in bars of playback: never, once at the start,
// or every квадрат (4 bars), 2 or 4 квадрата. A choice closes the menu.
import type { Crash } from "../domain/session";
import { crashLabel, useLabels } from "../labels";
import { useNav } from "../stores/useNav";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import MenuPanel from "./MenuPanel.vue";

const s = useSessionState();
const { send } = useSession();
const { openMenu } = useNav();
const t = useLabels();
const choices: Crash[] = ["never", "once", { every: 4 }, { every: 8 }, { every: 16 }];

function key(rule: Crash): string {
  return typeof rule === "string" ? rule : `every-${rule.every}`;
}

function choose(rule: Crash) {
  send({ type: "crash", rule });
  openMenu(null);
}
</script>

<template>
  <MenuPanel :title="t.crash" color="var(--crash)">
    <ChoiceRow
      :options="choices"
      :value="s.crash"
      :label="crashLabel"
      :key-of="key"
      column
      @choose="choose"
    />
  </MenuPanel>
</template>
