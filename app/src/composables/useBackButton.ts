import { onMounted, onUnmounted } from "vue";

/**
 * Android's Back, and Escape on a desktop: `back` closes what's open and
 * says whether it did. MainActivity asks the page first (`dpgBack`) and
 * leaves the app only when nothing was. Used once, by the shell.
 */
export function useBackButton(back: () => boolean) {
  function key(event: KeyboardEvent) {
    if (event.key === "Escape" && back()) event.preventDefault();
  }
  onMounted(() => {
    window.dpgBack = back;
    window.addEventListener("keydown", key);
  });
  onUnmounted(() => {
    delete window.dpgBack;
    window.removeEventListener("keydown", key);
  });
}
