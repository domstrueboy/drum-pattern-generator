<script setup lang="ts">
// Snare: the time feel; extra accents, Generate repeating one bar's and
// Random giving each bar its own; ghost notes, Generate repeating one
// bar's a level harder each press, and Random's own count spread over the
// whole pattern, at the level reached.
import type { Feel } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import CountRow from "../ui/CountRow.vue";
import Field from "../ui/Field.vue";
import RandomFrame from "../ui/RandomFrame.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const feels: Feel[] = ["basic", "half", "double"];
</script>

<template>
  <Field :caption="t.feel">
    <ChoiceRow
      :options="feels"
      :value="s.snare.feel"
      :label="(f) => t.feels[f]"
      @choose="(feel) => send({ type: 'feel', feel })"
    />
  </Field>
  <CountRow
    :name="t.extraAccents"
    :value="s.snare.accents.high"
    :low="s.snare.accents.low"
    :min="0"
    :max="s.limits.count"
    @change="(count) => send({ type: 'accents', count })"
    @generate="send({ type: 'generateAccents' })"
  />
  <RandomFrame
    :caption="t.eachBar"
    color="var(--snare)"
    :random="s.snare.accentRandom"
    :disabled="s.snare.accents.high === 0"
    @step="(step) => send({ type: 'random', part: 'accents', step })"
  />
  <CountRow
    :name="t.ghosts"
    :level="`${s.snare.ghostLevel}/${s.limits.ghostLevels}`"
    :value="s.snare.ghosts"
    :min="0"
    :max="s.limits.count"
    @change="(count) => send({ type: 'ghosts', count })"
    @generate="send({ type: 'generateGhosts' })"
  />
  <RandomFrame
    :caption="t.wholePattern"
    color="var(--snare)"
    :random="s.snare.ghostRandom"
    :count="s.snare.ghostRandomCount"
    :count-max="s.limits.count"
    @count="(count) => send({ type: 'ghostRandomCount', count })"
    @step="(step) => send({ type: 'random', part: 'ghosts', step })"
  />
</template>
