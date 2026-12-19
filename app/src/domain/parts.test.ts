import { describe, expect, it } from "vitest";
import { PARTS, color, fader, layers, soloMute } from "./parts";

describe("parts", () => {
  it("lists the kit, then the metronome", () => {
    expect(PARTS).toEqual(["hiHat", "snare", "kick", "crash", "metronome"]);
  });

  it("gives every part but the crash a level", () => {
    expect(PARTS.map(fader)).toEqual(["hiHat", "snare", "kick", null, "metronome"]);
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
});
