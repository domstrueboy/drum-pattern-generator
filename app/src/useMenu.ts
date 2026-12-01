import { ref } from "vue";
import type { DrumInstrument } from "./session";

/** A submenu: an instrument's, Bar skip's, the crash's, Sound's, Grooves' or Settings'. */
export type Menu = DrumInstrument | "barSkip" | "crash" | "sound" | "grooves" | "settings";

// One submenu open at a time, for the whole screen: the Bars row opens
// one of them, the kit four and the transport three.
const menu = ref<Menu | null>(null);

/** The open submenu, and a way to open one or close it (`null`). */
export function useMenu() {
  return {
    menu,
    open(which: Menu | null) {
      menu.value = which;
    },
  };
}
