<script setup lang="ts">
// Kick: base kicks with Generate, extra kicks with Generate (harder each
// press), and in a frame Random - each bar's 1 and its count spread over
// the whole pattern, in place of both.
import { markedLabel } from "../instruments";
import { useLabels } from "../labels";
import type { SessionState } from "../session";
import { useSession } from "../useSession";
import CountStepper from "./CountStepper.vue";
import MenuPanel from "./MenuPanel.vue";
import RandomStepper from "./RandomStepper.vue";

defineProps<{ s: SessionState }>();
const { send } = useSession();
const t = useLabels();
</script>

<template>
  <MenuPanel :title="markedLabel(t, s, 'kick')" color="var(--kick)">
    <div class="field">
      <span class="caption">{{ t.baseKicks }}</span>
      <div class="options">
        <CountStepper
          :value="s.kick.base.high"
          :low="s.kick.base.low"
          :min="0"
          :max="s.limits.count"
          :label="t.baseKicks"
          @change="(count) => send({ type: 'baseKicks', count })"
        />
        <button :disabled="s.kick.base.high === 0" @click="send({ type: 'generateBaseKicks' })">
          {{ t.generate }}
        </button>
      </div>
    </div>
    <div class="field">
      <span class="caption">{{ t.extraKicks }}</span>
      <div class="options">
        <CountStepper
          :value="s.kick.extra.high"
          :low="s.kick.extra.low"
          :min="0"
          :max="s.limits.count"
          :label="t.extraKicks"
          @change="(count) => send({ type: 'extraKicks', count })"
        />
        <button :disabled="s.kick.extra.high === 0" @click="send({ type: 'generateExtraKicks' })">
          {{ t.generate }}
        </button>
        <span v-if="s.kick.extra.high > 0" class="level">
          {{ t.difficulty }} {{ s.kick.extraLevel }}/{{ s.limits.extraKickLevels }}
        </span>
      </div>
    </div>
    <div class="frame">
      <div class="field">
        <span class="caption">{{ t.wholePattern }}</span>
        <div class="options">
          <CountStepper
            :value="s.kick.randomCount"
            :min="1"
            :max="s.limits.count"
            :label="t.wholePattern"
            @change="(count) => send({ type: 'kickRandomCount', count })"
          />
          <RandomStepper part="kicks" :random="s.kick.random" />
        </div>
      </div>
    </div>
  </MenuPanel>
</template>
