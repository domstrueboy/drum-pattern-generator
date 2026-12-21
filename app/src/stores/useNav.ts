// The screen's own state, apart from the session's: the tab, the sheet
// open over it, and Edit's grid. The one place it's kept, so what opens
// one thing and closes another - and what Back takes away - is decided
// here.
import { reactive, readonly } from "vue";
import type { Part } from "../domain/parts";
import type { EditGrid } from "../domain/notation/columns";

/** The screens the tab bar switches between. */
export type Tab = "pattern" | "sound" | "grooves" | "settings";

/** A sheet over Pattern: a part's, or Bar skip's variants. */
export type SheetName = Part | "barSkip";

const nav = reactive({
  tab: "pattern" as Tab,
  /** The sheet open, if one is: one at a time. */
  sheet: null as SheetName | null,
  /** Edit's grid: whether it's on, and whether 16ths were asked for. */
  edit: { on: false, fine: false } as EditGrid,
});

/** Switches screens; a sheet belongs to the screen it opened on, so it closes. */
function goTo(tab: Tab) {
  nav.tab = tab;
  nav.sheet = null;
}

/** Opens a sheet, or closes it if it's the one open: a button's second press. */
function toggleSheet(which: SheetName) {
  nav.sheet = nav.sheet === which ? null : which;
}

function closeSheet() {
  nav.sheet = null;
}

/** Turns Edit on or off; off, its grid goes back to 8ths for next time. */
function toggleEdit() {
  setEdit(!nav.edit.on);
}

function setEdit(on: boolean) {
  nav.edit.on = on;
  if (!on) nav.edit.fine = false;
}

function toggleFine() {
  nav.edit.fine = !nav.edit.fine;
}

/**
 * Android's Back: the sheet first, then Edit, then back to Pattern.
 * `false` once there's nothing left to close - the app then leaves.
 */
function back(): boolean {
  if (nav.sheet) {
    nav.sheet = null;
  } else if (nav.edit.on) {
    setEdit(false);
  } else if (nav.tab !== "pattern") {
    nav.tab = "pattern";
  } else {
    return false;
  }
  return true;
}

const view = readonly(nav);

/** The screen's own state, read-only, and the ways to change it. */
export function useNav() {
  return { nav: view, goTo, toggleSheet, closeSheet, toggleEdit, toggleFine, back };
}
