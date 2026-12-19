<script setup lang="ts">
// Kick: base kicks with Generate, extra kicks with Generate (harder each
// press), and Random - each bar's 1 and its own count spread over the
// whole pattern, in place of both while it plays.
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import CountRow from "../ui/CountRow.vue";
import RandomFrame from "../ui/RandomFrame.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
</script>

<template>
  <CountRow
    :name="t.baseKicks"
    :value="s.kick.base.high"
    :low="s.kick.base.low"
    :min="0"
    :max="s.limits.count"
    @change="(count) => send({ type: 'baseKicks', count })"
    @generate="send({ type: 'generateBaseKicks' })"
  />
  <CountRow
    :name="t.extraKicks"
    :level="s.kick.extra.high > 0 ? `${s.kick.extraLevel}/${s.limits.extraKickLevels}` : null"
    :value="s.kick.extra.high"
    :low="s.kick.extra.low"
    :min="0"
    :max="s.limits.count"
    @change="(count) => send({ type: 'extraKicks', count })"
    @generate="send({ type: 'generateExtraKicks' })"
  />
  <RandomFrame
    :caption="t.wholePattern"
    color="var(--kick)"
    :random="s.kick.random"
    :count="s.kick.randomCount"
    :count-max="s.limits.count"
    :note="s.kick.random.on ? t.kickRandomNote : null"
    @count="(count) => send({ type: 'kickRandomCount', count })"
    @step="(step) => send({ type: 'random', part: 'kicks', step })"
  />
</template>
