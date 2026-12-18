import { describe, expect, it } from "vitest";
import { sanitizeExportFilename } from "./sanitize-export-filename";

describe("sanitizeExportFilename", () => {
  it("strips path separators, traversal segments, and control chars", () => {
    for (const malicious of [
      "../../.config/autostart/x.desktop",
      "..\\..\\..\\evil.mp4",
      "sub/dir/export.mp4",
      "..\0evil.mp4",
      "   ..   ",
      ".",
      "",
    ]) {
      const safe = sanitizeExportFilename(malicious);
      expect(safe.length).toBeGreaterThan(0);
      expect(safe).not.toContain("/");
      expect(safe).not.toContain("\\");
      expect(safe).not.toContain("..");
      expect(safe).not.toContain("\0");
    }
  });

  it("prefixes Windows reserved device stems including superscript digits", () => {
    for (const reserved of [
      "CON",
      "con.mp4",
      "prn.mp4",
      "aux.mp4",
      "nul.mp4",
      "COM1.mp4",
      "LPT9.mp4",
      "COM¹.mp4",
      "COM².mp4",
      "COM³.mp4",
      "LPT¹.mp4",
      "LPT².mp4",
      "LPT³.mp4",
    ]) {
      const safe = sanitizeExportFilename(reserved);
      expect(safe.startsWith("_")).toBe(true);
    }
  });

  it("preserves ordinary filenames", () => {
    expect(sanitizeExportFilename("My Cut 01.mp4")).toBe("My Cut 01.mp4");
  });
});
