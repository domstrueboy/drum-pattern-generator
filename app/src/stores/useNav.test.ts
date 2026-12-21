import { beforeEach, describe, expect, it } from "vitest";
import { useNav } from "./useNav";

const { nav, goTo, toggleSheet, closeSheet, toggleEdit, toggleFine, back } = useNav();

describe("useNav", () => {
  beforeEach(() => {
    goTo("pattern");
    if (nav.edit.on) toggleEdit();
    if (nav.edit.fine) toggleFine();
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

  it("keeps Edit and its 16ths apart from the sheets", () => {
    toggleEdit();
    toggleFine();
    toggleSheet("kick");
    expect(nav.edit).toEqual({ on: true, fine: true });
  });

  it("leaves Edit on 8ths for next time", () => {
    toggleEdit();
    toggleFine();
    toggleEdit();
    expect(nav.edit).toEqual({ on: false, fine: false });
    toggleEdit();
    toggleFine();
    back();
    expect(nav.edit).toEqual({ on: false, fine: false });
  });

  it("goes back from the sheet, then Edit, then to Pattern, then out", () => {
    goTo("grooves");
    toggleEdit();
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
