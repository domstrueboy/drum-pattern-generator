// The screen's own state, apart from the session's: which menu is open
// and Edit's grid. The one place it's kept, so what opens one thing and
// closes another is decided here.
import { computed, reactive, readonly } from "vue";
import type { Part } from "../domain/parts";
import type { EditGrid } from "../domain/notation/columns";

/** A menu: a part's, Bar skip's, Sound's, Grooves' or Settings'. */
export type Menu = Part | "barSkip" | "sound" | "grooves" | "settings";

const nav = reactive({
  /** The menu open, if one is: one at a time, for the whole screen. */
  menu: null as Menu | null,
  /** Edit's grid: whether it's on, and whether 16ths were asked for. */
  edit: { on: false, fine: false } as EditGrid,
});

/** Opens a menu, or closes the one open (`null`). */
function openMenu(which: Menu | null) {
  nav.menu = which;
}

/** Opens a menu, or closes it if it's the one open: a button's second press. */
function toggleMenu(which: Menu) {
  nav.menu = nav.menu === which ? null : which;
}

function toggleEdit() {
  nav.edit.on = !nav.edit.on;
}

function toggleFine() {
  nav.edit.fine = !nav.edit.fine;
}

const view = readonly(nav);

/** The screen's own state, read-only, and the ways to change it. */
export function useNav() {
  return {
    nav: view,
    menu: computed(() => nav.menu),
    openMenu,
    toggleMenu,
    toggleEdit,
    toggleFine,
  };
}
