import { createApp } from "vue";
import App from "./App.vue";
// After App, so these come after the components' own styles, as when they
// were App's: a component's scoped rule and a shared one of the same weight
// resolve as they always did.
import "./styles/tokens.css";
import "./styles/base.css";

createApp(App).mount("#app");
