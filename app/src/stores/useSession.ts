// The session as the screen sees it: the latest snapshot from Rust, and
// the commands that change it. One for the whole screen.
import { computed, onMounted, onUnmounted, ref, type ComputedRef } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { AppSnapshot, Command, Instrument, Layer, SessionState } from "../domain/session";

const state = ref<AppSnapshot | null>(null);
// The last session seen: kept while a lost output reopens, so nothing
// under the screen's guard ever reads `null`.
const session = ref<SessionState | null>(null);

// Calls can resolve out of order - a refresh after a newer command - so
// one taken before the snapshot shown is dropped. Rust numbers them.
async function call(name: string, args?: Record<string, unknown>) {
  const snapshot = await invoke<AppSnapshot>(name, args);
  if (state.value && snapshot.seq < state.value.seq) return;
  state.value = snapshot;
  if (snapshot.session) session.value = snapshot.session;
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

/** The whole snapshot - the output's state and the session, if it has opened - and the commands. */
export function useSession() {
  return { state, send, pickSample };
}

const sessionState = computed(() => {
  if (!session.value) throw new Error("useSessionState: no session yet");
  return session.value;
});

/**
 * The session, for every component under the screen's guard (which
 * shows them only once an output has opened): never `null` there.
 */
export function useSessionState(): ComputedRef<SessionState> {
  return sessionState;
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
