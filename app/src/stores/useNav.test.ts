import { beforeEach, describe, expect, it } from "vitest";
import { useNav } from "./useNav";

const { nav, openMenu, toggleMenu, toggleEdit, toggleFine } = useNav();

describe("useNav", () => {
  beforeEach(() => {
    openMenu(null);
    if (nav.edit.on) toggleEdit();
    if (nav.edit.fine) toggleFine();
  });

  it("opens a menu, and closes it on its button's second press", () => {
    toggleMenu("snare");
    expect(nav.menu).toBe("snare");
    toggleMenu("snare");
    expect(nav.menu).toBeNull();
  });

  it("keeps one menu open at a time", () => {
    toggleMenu("snare");
    toggleMenu("sound");
    expect(nav.menu).toBe("sound");
  });

  it("keeps Edit and its 16ths apart from the menus", () => {
    toggleEdit();
    toggleFine();
    toggleMenu("kick");
    expect(nav.edit).toEqual({ on: true, fine: true });
  });
});
