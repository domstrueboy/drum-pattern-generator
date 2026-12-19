import { onUnmounted, ref } from "vue";

/** On its side, with room for two columns: the shell's layout changes. */
const QUERY = "(orientation: landscape) and (min-width: 600px)";

/** Whether the screen is on its side, kept up to date as it turns. */
export function useLandscape() {
  const media = window.matchMedia(QUERY);
  const landscape = ref(media.matches);
  const turn = () => (landscape.value = media.matches);
  media.addEventListener("change", turn);
  onUnmounted(() => media.removeEventListener("change", turn));
  return landscape;
}
