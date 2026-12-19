<script setup lang="ts">
// Pattern: Bars, the notation, and the part buttons under it. With the
// notation in one line, the kit drawing takes the room left; stacked, the
// notation takes it all. On its side the shell puts the kit elsewhere.
import type { Playhead } from "../domain/session";
import BarsRow from "../pattern/BarsRow.vue";
import KitPicture from "../pattern/KitPicture.vue";
import NotationView from "../pattern/NotationView.vue";
import PartBar from "../pattern/PartBar.vue";
import { useSessionState } from "../stores/useSession";

/** `fit`: the notation fits the height it's given, and the kit drawing
 * isn't here - both as the shell on its side wants. */
defineProps<{ playhead: Playhead | null; fit?: boolean }>();
const s = useSessionState();
</script>

<template>
  <div class="pattern">
    <BarsRow />
    <NotationView class="notation" :class="s.view" :playhead="playhead" :fit="fit" />
    <KitPicture v-if="s.view === 'scrolled' && !fit" :playhead="playhead" />
    <div v-else-if="s.view === 'scrolled'" class="room"></div>
    <PartBar />
  </div>
</template>

<style scoped>
.pattern {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}

.notation {
  flex: 1 1 auto;
  min-height: 0;
  overflow-y: auto;
}

/* In one line the notation is a bar high; the kit takes the rest. */
.notation.scrolled {
  flex: none;
}

.room {
  flex: 1;
}
</style>
