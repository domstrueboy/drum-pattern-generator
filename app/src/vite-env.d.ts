/// <reference types="vite/client" />

declare module "*.vue" {
  import type { DefineComponent } from "vue";
  const component: DefineComponent<{}, {}, any>;
  export default component;
}

/**
 * Android's orientation calls (MainActivity.kt); absent on the desktop.
 * A rotation is an index into `ROTATIONS`; `hold(-1)` lets the screen turn.
 */
interface Window {
  DpgOrientation?: { rotation(): number; hold(rotation: number): void };
}
