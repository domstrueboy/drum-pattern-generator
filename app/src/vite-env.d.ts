/// <reference types="vite/client" />

declare module "*.vue" {
  import type { DefineComponent } from "vue";
  const component: DefineComponent<{}, {}, any>;
  export default component;
}

/**
 * Android's calls (MainActivity.kt); absent on the desktop. A rotation is
 * an index into `ROTATIONS`; `hold(-1)` lets the screen turn. `bars()` is
 * the system bars' room, `top,right,bottom,left` in CSS px. `dpgBack` is
 * the page's own, which MainActivity calls on Back: `true` if it closed
 * something, so the app stays.
 */
interface Window {
  DpgOrientation?: { rotation(): number; hold(rotation: number): void };
  DpgInsets?: { bars(): string };
  dpgBack?: () => boolean;
}
