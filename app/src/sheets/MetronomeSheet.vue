<script setup lang="ts">
// The metronome: how many clicks a beat, and which of the six sounds.
// Its level is on its part button, on and off on the dashboard.
import type { ClickSound, Subdivision } from "../domain/session";
import { useLabels } from "../labels";
import { useSession, useSessionState } from "../stores/useSession";
import ChoiceRow from "../ui/ChoiceRow.vue";
import Field from "../ui/Field.vue";

const s = useSessionState();
const { send } = useSession();
const t = useLabels();
const subdivisions: Subdivision[] = ["4", "8", "8t", "16"];
const sounds: ClickSound[] = ["click", "ableton", "cowbell", "clave", "bongo", "electronic"];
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
    <ChoiceRow
      :options="sounds"
      :value="s.metronomeSound"
      :label="(sound) => t.clickSounds[sound]"
      tone="on"
      :columns="3"
      @choose="(sound) => send({ type: 'metronomeSound', sound })"
    />
  </Field>
</template>
