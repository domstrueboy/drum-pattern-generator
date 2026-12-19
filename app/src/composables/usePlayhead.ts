import { onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { Playhead } from "../domain/session";

/**
 * The playhead, asked of Rust once a screen frame while `playing` is
 * true; `null` while stopped. Rust places it, latency and all; this only
 * fetches it.
 */
export function usePlayhead(playing: () => boolean) {
  const playhead = ref<Playhead | null>(null);
  // Each Start begins a new loop; a loop from before a quick Stop and
  // Start sees it is stale and ends, so only one ever asks.
  let loop = 0;
  async function frame(mine: number) {
    if (mine !== loop) return;
    const p = await invoke<Playhead | null>("playhead");
    if (mine !== loop) return;
    playhead.value = p;
    requestAnimationFrame(() => frame(mine));
  }
  watch(
    playing,
    (on) => {
      const mine = ++loop;
      if (on) requestAnimationFrame(() => frame(mine));
      else playhead.value = null;
    },
    { immediate: true },
  );
  onUnmounted(() => loop++);
  return playhead;
}
