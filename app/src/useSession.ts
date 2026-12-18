import { onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { AppSnapshot, Command, Instrument, Layer, Playhead } from "./session";

// One snapshot for the whole screen: every component reads the same one.
const state = ref<AppSnapshot | null>(null);

// Calls can resolve out of order - a refresh after a newer command - so
// one taken before the snapshot shown is dropped. Rust numbers them.
async function call(name: string, args?: Record<string, unknown>) {
  const snapshot = await invoke<AppSnapshot>(name, args);
  if (state.value && snapshot.seq < state.value.seq) return;
  state.value = snapshot;
}

async function send(command: Command) {
  await call("send", { command });
}

/** Opens the system's file picker for the kit playing; Rust reads the file. */
async function pickSample(instrument: Instrument, layer: Layer) {
  await call("pick_sample", { instrument, layer });
}

async function refresh() {
  await call("snapshot");
}

/** The session's latest snapshot, and a way to send it commands. */
export function useSession() {
  return { state, send, pickSample };
}

/**
 * Fetches a snapshot every second while mounted: it brings the latency
 * and xruns up to date and lets the shell reopen a lost output. Nothing
 * here keeps time. Used once, by the app.
 */
export function useRefresh() {
  let timer: number | undefined;
  onMounted(() => {
    refresh();
    timer = window.setInterval(refresh, 1000);
  });
  onUnmounted(() => window.clearInterval(timer));
}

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
