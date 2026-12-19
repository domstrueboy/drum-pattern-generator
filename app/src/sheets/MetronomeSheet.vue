<script setup lang="ts">
// The metronome: how many clicks a beat, and its sound - each press of
// the sound button steps to the next. Its level is on its part button,
// on and off on the dashboard.
import type { Subdivision } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import Field from "../ui/Field.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const subdivisions: Subdivision[] = ["4", "8", "8t", "16"];
</script>

<template>
  <Field :caption="t.pulse">
    <ChoiceRow
      :options="subdivisions"
      :value="s.subdivision"
      :label="(value) => t.subdivisions[value]"
      tone="on"
      square
      dense
      @choose="(value) => send({ type: 'subdivision', value })"
    />
  </Field>
  <Field :caption="t.sound">
    <div class="options">
      <button class="wide" @click="send({ type: 'metronomeSound' })">
        🔊 {{ t.clickSounds[s.metronomeSound] }}
      </button>
    </div>
  </Field>
</template>
