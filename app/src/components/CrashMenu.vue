<script setup lang="ts">
// Where the crash plays, in bars of playback: never, once at the start,
// or every квадрат (4 bars), 2 or 4 квадрата. A choice closes the menu.
import { useLabels } from "../labels";
import type { Crash, SessionState } from "../session";
import { useMenu } from "../useMenu";
import { useSession } from "../useSession";
import MenuPanel from "./MenuPanel.vue";

defineProps<{ s: SessionState }>();
const { send } = useSession();
const { open } = useMenu();
const t = useLabels();
const choices: Crash[] = ["never", "once", { every: 4 }, { every: 8 }, { every: 16 }];

function key(rule: Crash): string {
  return typeof rule === "string" ? rule : `every-${rule.every}`;
}

function label(rule: Crash): string {
  if (rule === "never") return t.crashNever;
  if (rule === "once") return t.crashOnce;
  return t.crashEvery(rule.every);
}

function choose(rule: Crash) {
  send({ type: "crash", rule });
  open(null);
}
</script>

<template>
  <MenuPanel :title="t.crash" color="var(--crash)">
    <div class="choices">
      <button
        v-for="rule in choices"
        :key="key(rule)"
        :class="{ selected: key(s.crash) === key(rule) }"
        @click="choose(rule)"
      >
        {{ label(rule) }}
      </button>
    </div>
  </MenuPanel>
</template>

<style scoped>
.choices {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 6px;
}
</style>
