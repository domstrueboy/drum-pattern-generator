// The screen's own state, apart from the session's: the tab, the sheet
// open over it, and Edit - its grid, and whether it's asking to clear the
// notes between the 8ths. The one place it's kept, so what opens one
// thing and closes another - and what Back takes away - is decided here.
import { reactive, readonly } from "vue";
import type { Part } from "../domain/parts";
import type { EditGrid } from "../domain/notation/columns";

/** The screens the tab bar switches between. */
export type Tab = "pattern" | "sound" | "grooves" | "settings";

/** A sheet over Pattern: a part's, or Bar skip's variants. */
export type SheetName = Part | "barSkip";

/** Edit: its grid, and whether it's asking to clear the notes between the 8ths. */
export interface EditState extends EditGrid {
  asking: boolean;
}

const nav = reactive({
  tab: "pattern" as Tab,
  /** The sheet open, if one is: one at a time. */
  sheet: null as SheetName | null,
  /** Edit: whether it's on, whether 16ths were asked for, and whether
   * it's asking to clear the notes between the 8ths. */
  edit: { on: false, fine: false, asking: false } as EditState,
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

/**
 * ✎ pressed, with `between` notes off the 8ths: off, 8, 16, off again.
 * Notes between the 8ths make the grid 16 from the start, so the press
 * that would give 8 asks to clear them instead; asked already, a press
 * leaves Edit with the notes kept.
 */
function pressEdit(between: number) {
  const edit = nav.edit;
  if (!edit.on) edit.on = true;
  else if (edit.asking || edit.fine) leaveEdit();
  else if (between > 0) edit.asking = true;
  else edit.fine = true;
}

/** The question answered: Clear keeps Edit on (8, once the notes are gone); ✕ leaves it. */
function answerClear(cleared: boolean) {
  if (cleared) nav.edit.asking = false;
  else leaveEdit();
}

/** Edit off: at 8 next time, asking nothing. */
function leaveEdit() {
  nav.edit.on = false;
  nav.edit.fine = false;
  nav.edit.asking = false;
}

/**
 * Android's Back: the sheet first, then Edit, then back to Pattern.
 * `false` once there's nothing left to close - the app then leaves.
 */
function back(): boolean {
  if (nav.sheet) {
    nav.sheet = null;
  } else if (nav.edit.on) {
    leaveEdit();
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
  return { nav: view, goTo, toggleSheet, closeSheet, pressEdit, answerClear, back };
}
