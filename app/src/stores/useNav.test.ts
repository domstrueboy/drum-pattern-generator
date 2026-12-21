import { beforeEach, describe, expect, it } from "vitest";
import { useNav } from "./useNav";

const { nav, goTo, toggleSheet, closeSheet, pressEdit, answerClear, back } = useNav();

const OFF = { on: false, fine: false, asking: false };

describe("useNav", () => {
  beforeEach(() => {
    while (back()) {
      // Back until there's nothing left to close: Pattern, no sheet, Edit off.
    }
  });

  it("opens a sheet, and closes it on its button's second press", () => {
    toggleSheet("snare");
    expect(nav.sheet).toBe("snare");
    toggleSheet("snare");
    expect(nav.sheet).toBeNull();
  });

  it("keeps one sheet open at a time", () => {
    toggleSheet("snare");
    toggleSheet("metronome");
    expect(nav.sheet).toBe("metronome");
    closeSheet();
    expect(nav.sheet).toBeNull();
  });

  it("closes the sheet on another tab", () => {
    toggleSheet("kick");
    goTo("sound");
    expect(nav).toMatchObject({ tab: "sound", sheet: null });
  });

  it("steps Edit through 8 and 16, then off", () => {
    pressEdit(0);
    expect(nav.edit).toEqual({ on: true, fine: false, asking: false });
    pressEdit(0);
    expect(nav.edit).toEqual({ on: true, fine: true, asking: false });
    pressEdit(0);
    expect(nav.edit).toEqual(OFF);
  });

  it("asks to clear the notes between the 8ths where 8 would come", () => {
    pressEdit(4);
    expect(nav.edit).toEqual({ on: true, fine: false, asking: false });
    pressEdit(4);
    expect(nav.edit).toEqual({ on: true, fine: false, asking: true });
  });

  it("leaves Edit with the notes kept on a press while it asks", () => {
    pressEdit(4);
    pressEdit(4);
    pressEdit(4);
    expect(nav.edit).toEqual(OFF);
  });

  it("keeps Edit on when the notes are cleared, ready for 16 again", () => {
    pressEdit(4);
    pressEdit(4);
    answerClear(true);
    expect(nav.edit).toEqual({ on: true, fine: false, asking: false });
    pressEdit(0);
    expect(nav.edit).toEqual({ on: true, fine: true, asking: false });
  });

  it("leaves Edit on ✕ while it asks", () => {
    pressEdit(4);
    pressEdit(4);
    answerClear(false);
    expect(nav.edit).toEqual(OFF);
  });

  it("gives up the question with Edit on Back", () => {
    pressEdit(4);
    pressEdit(4);
    expect(back()).toBe(true);
    expect(nav.edit).toEqual(OFF);
  });

  it("asks nothing of a groove of 8ths at 16", () => {
    pressEdit(0);
    pressEdit(0);
    pressEdit(4);
    expect(nav.edit).toEqual(OFF);
  });

  it("keeps Edit and its 16ths apart from the sheets", () => {
    pressEdit(0);
    pressEdit(0);
    toggleSheet("kick");
    expect(nav.edit).toEqual({ on: true, fine: true, asking: false });
  });

  it("starts Edit at 8 next time", () => {
    pressEdit(0);
    pressEdit(0);
    back();
    pressEdit(0);
    expect(nav.edit).toEqual({ on: true, fine: false, asking: false });
  });

  it("goes back from the sheet, then Edit, then to Pattern, then out", () => {
    goTo("grooves");
    pressEdit(0);
    toggleSheet("barSkip");
    expect(back()).toBe(true);
    expect(nav.sheet).toBeNull();
    expect(back()).toBe(true);
    expect(nav.edit.on).toBe(false);
    expect(back()).toBe(true);
    expect(nav.tab).toBe("pattern");
    expect(back()).toBe(false);
  });
});
