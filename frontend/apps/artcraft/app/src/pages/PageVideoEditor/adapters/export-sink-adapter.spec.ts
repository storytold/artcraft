import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  downloadDir: vi.fn(async () => "/Users/alice/Downloads"),
  downloadUrlToPath: vi.fn(async (_url: string, _path: string) => undefined),
  promptDownloadLocationIfNeeded: vi.fn(
    async (_url: string) => undefined as string | null | undefined,
  ),
  uploadByKind: vi.fn(async () => undefined),
  sanitizeExportFilename: vi.fn((rawName: string) => {
    let withoutControl = "";
    for (let i = 0; i < rawName.length; i += 1) {
      const code = rawName.charCodeAt(i);
      if (code >= 0x20 && code !== 0x7f) {
        withoutControl += rawName[i];
      }
    }
    return (
      withoutControl
        .replace(/[<>:"/\\|?*]/g, "-")
        .replace(/\.{2,}/g, "-")
        .replace(/^[\s.-]+|[\s.]+$/g, "") || "export"
    );
  }),
}));

vi.mock("@tauri-apps/api/path", () => ({
  downloadDir: mocks.downloadDir,
}));

vi.mock("@storyteller/tauri-api", () => ({
  downloadUrlToPath: mocks.downloadUrlToPath,
  promptDownloadLocationIfNeeded: mocks.promptDownloadLocationIfNeeded,
}));

vi.mock("@storyteller/ui-video-editor", () => ({
  kindFromMime: vi.fn(() => "video"),
  sanitizeExportFilename: mocks.sanitizeExportFilename,
}));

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

  it("keeps resolved download paths directly inside POSIX and Windows directories", () => {
    const posixDir = "/Users/alice/Downloads/";
    const posixPath = buildSafeDownloadPath(
      posixDir,
      "../../.config/autostart/x.desktop",
    );
    expect(posixPath.startsWith("/Users/alice/Downloads/")).toBe(true);
    expect(posixPath.slice("/Users/alice/Downloads/".length)).not.toContain("/");
    expect(posixPath).not.toContain("..");

    // Literal backslashes in POSIX directory names must not flip separator syntax.
    const posixBackslashPath = buildSafeDownloadPath(
      "/tmp/alice\\work/Downloads",
      "video.mp4",
    );
    expect(posixBackslashPath).toBe("/tmp/alice\\work/Downloads/video.mp4");

    const posixTrailingBackslash = buildSafeDownloadPath(
      "/tmp/alice\\",
      "video.mp4",
    );
    expect(posixTrailingBackslash).toBe("/tmp/alice\\/video.mp4");

    const winDir = "C:\\Users\\alice\\Downloads\\";
    const winPath = buildSafeDownloadPath(winDir, "..\\..\\secret.mp4");
    expect(winPath.startsWith("C:\\Users\\alice\\Downloads\\")).toBe(true);
    expect(winPath.slice("C:\\Users\\alice\\Downloads\\".length)).not.toContain("\\");
    expect(winPath).not.toContain("..");
  });

  it("rejects an empty download directory or unsanitized escape", () => {
    expect(() => buildSafeDownloadPath("", "video.mp4")).toThrow();
    mocks.sanitizeExportFilename.mockReturnValueOnce("../escape.mp4");
    expect(() => buildSafeDownloadPath("/Users/alice/Downloads", "../escape.mp4")).toThrow();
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
