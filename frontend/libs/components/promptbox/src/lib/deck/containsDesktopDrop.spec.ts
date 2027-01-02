import { describe, expect, it } from "vitest";
import { containsDesktopDrop } from "./containsDesktopDrop";

describe("desktop prompt drops", () => {
  const bounds = { left: 159, top: 651, right: 1049, bottom: 675 };

  it("accepts the AppKit position reported on a Retina display", () => {
    const position = { x: 604, y: 663 };
    expect(containsDesktopDrop(bounds, position, "macos", 2)).toBe(true);
  });

  it("does not accept drops outside the prompt by trying both scales", () => {
    const outside = { x: 1208, y: 1326 };
    expect(containsDesktopDrop(bounds, outside, "macos", 2)).toBe(false);
  });

  it.each(["windows", "linux"] as const)(
    "keeps scaling physical coordinates on %s",
    (platform) => {
      const physical = { x: 906, y: 994.5 };
      expect(containsDesktopDrop(bounds, physical, platform, 1.5)).toBe(true);
      expect(containsDesktopDrop(bounds, physical, platform, 1)).toBe(false);
    },
  );

  it("includes the top left and excludes the bottom and right edges", () => {
    for (const [x, y, inside] of [
      [159, 651, true],
      [1049, 651, false],
      [159, 675, false],
    ] as const) {
      expect(containsDesktopDrop(bounds, { x, y }, "macos", 1)).toBe(inside);
    }
  });
});
