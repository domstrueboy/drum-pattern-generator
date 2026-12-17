import { createApp } from "vue";
import App from "./App.vue";
// After App, so these come after the components' own styles, as when they
// were App's: a component's scoped rule and a shared one of the same weight
// resolve as they always did.
import "./styles/tokens.css";
import "./styles/base.css";

// Edge to edge on Android the page lies under the system bars, and the
// web view's safe-area insets cover only the camera: the bars' room comes
// from MainActivity, again whenever it changes.
function insets() {
  const bars = window.DpgInsets?.bars().split(",");
  if (!bars) return;
  const style = document.documentElement.style;
  ["top", "right", "bottom", "left"].forEach((side, i) =>
    style.setProperty(`--bar-${side}`, `${bars[i]}px`),
  );
}
insets();
window.addEventListener("dpginsets", insets);

createApp(App).mount("#app");
