import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { sanitizeExportFilename } from "@storyteller/ui-video-editor";

const mocks = vi.hoisted(() => ({
  downloadDir: vi.fn(async () => "/Users/alice/Downloads"),
  downloadUrlToPath: vi.fn(async () => undefined),
  promptDownloadLocationIfNeeded: vi.fn(async () => undefined as string | null | undefined),
  uploadByKind: vi.fn(async () => undefined),
}));

vi.mock("@tauri-apps/api/path", () => ({
  downloadDir: mocks.downloadDir,
}));

vi.mock("@storyteller/tauri-api", () => ({
  downloadUrlToPath: mocks.downloadUrlToPath,
  promptDownloadLocationIfNeeded: mocks.promptDownloadLocationIfNeeded,
}));

vi.mock("@storyteller/ui-video-editor", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@storyteller/ui-video-editor")>();
  return {
    ...actual,
    kindFromMime: vi.fn(() => "video"),
  };
});

vi.mock("./upload-by-kind", () => ({
  uploadByKind: mocks.uploadByKind,
}));

import {
  buildSafeDownloadPath,
  tauriExportSinkAdapter,
} from "./export-sink-adapter";

describe("export-sink-adapter path safety", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    vi.stubGlobal("URL", {
      createObjectURL: vi.fn(() => "blob:mock-url"),
      revokeObjectURL: vi.fn(),
    });
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("strips path separators, traversal segments, and control chars from filenames", () => {
    for (const malicious of [
      "../../.config/autostart/x.desktop",
      "..\\..\\..\\evil.mp4",
      "sub/dir/export.mp4",
      "..\0evil.mp4",
      "CON.mp4",
      "   ..   ",
    ]) {
      const safe = sanitizeExportFilename(malicious);
      expect(safe.length).toBeGreaterThan(0);
      expect(safe).not.toContain("/");
      expect(safe).not.toContain("\\");
      expect(safe).not.toContain("..");
      expect(safe).not.toContain("\0");
    }
  });

  it("keeps resolved download paths directly inside the target directory", () => {
    const posixDir = "/Users/alice/Downloads/";
    const posixPath = buildSafeDownloadPath(
      posixDir,
      "../../.config/autostart/x.desktop",
    );
    expect(posixPath.startsWith("/Users/alice/Downloads/")).toBe(true);
    expect(posixPath.slice("/Users/alice/Downloads/".length)).not.toContain("/");
    expect(posixPath).not.toContain("..");

    const winDir = "C:\\Users\\alice\\Downloads\\";
    const winPath = buildSafeDownloadPath(winDir, "..\\..\\secret.mp4");
    expect(winPath.startsWith("C:\\Users\\alice\\Downloads\\")).toBe(true);
    expect(winPath.slice("C:\\Users\\alice\\Downloads\\".length)).not.toContain("\\");
    expect(winPath).not.toContain("..");
  });

  it("rejects an empty download directory", () => {
    expect(() => buildSafeDownloadPath("", "video.mp4")).toThrow();
  });

  it("sanitizes traversal artifact filenames before calling downloadUrlToPath", async () => {
    mocks.downloadDir.mockResolvedValueOnce("/Users/alice/Downloads");
    const saved = await tauriExportSinkAdapter.accept(
      {
        blob: new Blob(["data"], { type: "video/mp4" }),
        filename: "../../.config/autostart/x.desktop",
        mime: "video/mp4",
      },
      { saveToDisk: true, saveToLibrary: false },
    );

    expect(mocks.downloadUrlToPath).toHaveBeenCalledTimes(1);
    const [, targetPath] = mocks.downloadUrlToPath.mock.calls[0];
    expect(targetPath.startsWith("/Users/alice/Downloads/")).toBe(true);
    expect(targetPath.slice("/Users/alice/Downloads/".length)).not.toContain("/");
    expect(targetPath).not.toContain("..");
    expect(saved).toBe(targetPath);
  });
});
