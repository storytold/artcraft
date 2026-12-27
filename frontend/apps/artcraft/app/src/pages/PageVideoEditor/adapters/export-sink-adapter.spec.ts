import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { clearMocks, mockIPC } from "@tauri-apps/api/mocks";
import { BaseDirectory } from "@tauri-apps/api/path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const mocks = vi.hoisted(() => ({
  uploadByKind: vi.fn(async () => undefined),
}));

vi.mock("@storyteller/ui-video-editor", async (importOriginal) => {
  const actual =
    await importOriginal<typeof import("@storyteller/ui-video-editor")>();
  return {
    ...actual,
    sanitizeExportFilename: vi.fn(actual.sanitizeExportFilename),
  };
});

vi.mock("./upload-by-kind", () => ({
  uploadByKind: mocks.uploadByKind,
}));

import { sanitizeExportFilename } from "@storyteller/ui-video-editor";
import {
  buildSafeDownloadPath,
  tauriExportSinkAdapter,
} from "./export-sink-adapter";

async function readBlobBytes(blob: Blob): Promise<Buffer> {
  if (typeof blob.arrayBuffer === "function") {
    return Buffer.from(await blob.arrayBuffer());
  }
  return new Promise<Buffer>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      resolve(Buffer.from(reader.result as ArrayBuffer));
    };
    reader.onerror = () => {
      reject(reader.error ?? new Error("Failed to read Blob"));
    };
    reader.readAsArrayBuffer(blob);
  });
}

describe("export-sink-adapter path safety", () => {
  let tempRoot: string;
  let downloadsDir: string;
  const blobContents = new Map<string, Blob>();
  const uploadCalls: Array<{ url: string; filePath: string }> = [];

  beforeEach(() => {
    vi.clearAllMocks();
    blobContents.clear();
    uploadCalls.length = 0;
    window.localStorage.clear();

    tempRoot = fs.mkdtempSync(path.join(os.tmpdir(), "artcraft-export-sink-"));
    downloadsDir = path.join(tempRoot, "Downloads");
    fs.mkdirSync(downloadsDir, { recursive: true });

    let nextBlobId = 0;
    vi.stubGlobal("URL", {
      createObjectURL: vi.fn((blob: Blob) => {
        nextBlobId += 1;
        const objectUrl = `blob:test-${nextBlobId}`;
        // Keep the Blob so the IPC handler can read and write its real bytes.
        blobContents.set(objectUrl, blob);
        return objectUrl;
      }),
      revokeObjectURL: vi.fn((objectUrl: string) => {
        blobContents.delete(objectUrl);
      }),
    });

    mockIPC(async (cmd, payload) => {
      if (cmd === "plugin:path|resolve_directory") {
        const args = payload as { directory?: number } | undefined;
        if (args?.directory === BaseDirectory.Download) {
          return downloadsDir;
        }
      }
      if (cmd === "plugin:upload|download") {
        const args = payload as { url: string; filePath: string };
        uploadCalls.push({ url: args.url, filePath: args.filePath });
        // Simulate the IPC write target in a temp dir so tests check both
        // the sanitized path forwarded across `plugin:upload|download` and the
        // Blob bytes written there (this mocks the native Tauri backend rather
        // than testing Rust/OS-level filesystem canonicalization).
        const blob = blobContents.get(args.url);
        if (!blob) {
          throw new Error(`Missing Blob for object URL: ${args.url}`);
        }
        const data = await readBlobBytes(blob);
        fs.writeFileSync(args.filePath, data);
        return args.filePath;
      }
      throw new Error(`Unexpected Tauri IPC command: ${cmd}`);
    });
  });

  afterEach(() => {
    clearMocks();
    vi.unstubAllGlobals();
    fs.rmSync(tempRoot, { recursive: true, force: true });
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
    vi.mocked(sanitizeExportFilename).mockReturnValueOnce("../escape.mp4");
    expect(() => buildSafeDownloadPath("/Users/alice/Downloads", "../escape.mp4")).toThrow();
  });

  it.each([
    "../../.config/autostart/x.desktop",
    "..\\..\\secret.mp4",
    "COM\u00B9.mp4",
  ])(
    "sanitizes %s with the real sanitizer and writes only inside Downloads via Tauri IPC",
    async (rawFilename) => {
      const progressEvents: Array<{ destination: string; status: string }> = [];
      const blob = new Blob(["rendered-video-bytes"], { type: "video/mp4" });

      const saved = await tauriExportSinkAdapter.accept(
        {
          blob,
          filename: rawFilename,
          mime: "video/mp4",
        },
        {
          saveToDisk: true,
          saveToLibrary: false,
          onProgress: (event) => progressEvents.push(event),
        },
      );

      expect(sanitizeExportFilename).toHaveBeenCalledWith(rawFilename);
      expect(uploadCalls).toHaveLength(1);
      expect(saved).toBe(uploadCalls[0].filePath);
      expect(saved).not.toBeNull();

      const resolvedSaved = path.resolve(saved as string);
      const resolvedDownloads = path.resolve(downloadsDir);
      expect(path.dirname(resolvedSaved)).toBe(resolvedDownloads);
      expect(path.basename(resolvedSaved)).toBe(sanitizeExportFilename(rawFilename));

      expect(fs.existsSync(resolvedSaved)).toBe(true);
      expect(fs.readFileSync(resolvedSaved)).toEqual(
        Buffer.from("rendered-video-bytes"),
      );
      expect(fs.existsSync(path.join(tempRoot, "secret.mp4"))).toBe(false);
      expect(fs.existsSync(path.join(tempRoot, ".config"))).toBe(false);
      expect(progressEvents).toEqual([
        { destination: "disk", status: "pending" },
        { destination: "disk", status: "success" },
      ]);
    },
  );
});
