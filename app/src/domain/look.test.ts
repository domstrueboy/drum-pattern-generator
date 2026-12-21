// @ts-expect-error no @types/node, as in vite.config.ts: the tests run in Node
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { LOOKS, ink } from "./look";

// Read as a file: Vitest hands a CSS import back empty.
const tokens: string = readFileSync(new URL("../styles/tokens.css", import.meta.url), "utf8");

/** tokens.css's --text in the block that starts with `selector`. */
function text(selector: string): string | undefined {
  const block = tokens.slice(tokens.indexOf(`${selector} {`));
  return block.match(/--text: ([^;]+);/)?.[1];
}

describe("ink", () => {
  it("is tokens.css's text colour for every theme, dark ink on a light one", () => {
    const dark = text(":root");
    const light = text(':root[data-theme="light"]');
    expect(dark).toBeDefined();
    expect(light).not.toBe(dark);
    for (const look of Object.values(LOOKS)) {
      expect(ink(look)).toBe(look.light ? light : dark);
    }
  });
});
