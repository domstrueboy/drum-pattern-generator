import { describe, expect, it } from "vitest";
import type { Labels } from "../labels";
import type { SessionState } from "./session";
import { PARTS, color, fader, fill, layers, markedLabel, soloMute } from "./parts";

describe("parts", () => {
  it("lists the kit, then the metronome", () => {
    expect(PARTS).toEqual(["hiHat", "snare", "kick", "crash", "metronome"]);
  });

  it("gives every part a level", () => {
    expect(PARTS.map(fader)).toEqual(["hiHat", "snare", "kick", "crash", "metronome"]);
  });

  it("gives solo and mute to the three drums only", () => {
    expect(PARTS.filter(soloMute)).toEqual(["hiHat", "snare", "kick"]);
  });

  it("offers a ghost file for the snare only", () => {
    expect(layers("snare")).toEqual(["normal", "ghost"]);
    expect(layers("kick")).toEqual(["normal"]);
  });

  it("colours the metronome in its amber", () => {
    expect(color("metronome")).toBe("var(--on)");
    expect(color("hiHat")).toBe("var(--hi-hat)");
  });

  it("marks a part with notes set by hand, the mark kept on its last word", () => {
    const t = { instruments: { hiHat: "Хай-хет" }, crash: "Крэш" } as unknown as Labels;
    const s = (edited: boolean) => ({ hiHat: { edited } }) as unknown as SessionState;
    expect(markedLabel(t, s(true), "hiHat")).toBe("Хай-хет\u00a0*");
    expect(markedLabel(t, s(false), "hiHat")).toBe("Хай-хет");
    expect(markedLabel(t, s(true), "crash")).toBe("Крэш");
  });

  it("fills an open part softly, the metronome as a switch that's on", () => {
    expect(fill("hiHat")).toEqual({ fill: "var(--hi-hat-fill)", ink: "var(--hi-hat-ink)" });
    expect(fill("crash")).toEqual({ fill: "var(--crash-fill)", ink: "var(--crash-ink)" });
    expect(fill("metronome")).toEqual({ fill: "var(--on-fill)", ink: "var(--on-ink)" });
  });
});
