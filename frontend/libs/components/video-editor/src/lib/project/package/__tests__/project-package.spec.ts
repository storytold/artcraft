// @vitest-environment node
// Node's Blob and DecompressionStream match the browser's; the jsdom ones
// lack the stream APIs the ZIP reader relies on.
import { describe, expect, test } from "vitest";

import type { EditorCore } from "../../../core";
import type { MediaHandle } from "../../../adapters/types";
import type { MediaAsset } from "../../../media/types";
import type { TProject } from "../../types";
import type { AudioTrack } from "../../../timeline/types";
import { buildDefaultScene } from "../../../timeline/scenes";
import { ZERO_MEDIA_TIME } from "../../../wasm";
import { deserializeProjectDocument } from "../../../services/storage/serialization";
import {
  exportProjectPackage,
  importProjectPackage,
  readProjectPackage,
} from "../project-package";
import { readZip, writeStoredZip } from "../zip";

describe("project packages", () => {
  test("an exported project opens as a new project that uses the host's copies of its media", async () => {
    const source = fakeEditor({
      project: sampleProject(),
      assets: sampleAssets(),
    });
    const { blob } = await exportProjectPackage({ editor: source.editor });
    const target = fakeEditor({});

    const opened = await importProjectPackage({
      editor: target.editor,
      file: blob,
    });

    expect(opened.metadata.id).not.toBe(source.project!.metadata.id);
    expect(opened.metadata.name).toBe(source.project!.metadata.name);
    const used = mediaIdsIn(opened);
    expect(used.length).toBe(mediaIdsIn(source.project!).length);
    for (const id of used)
      expect(target.uploaded.map((h) => h.id)).toContain(id);
    // Every original file reached the host unchanged.
    const sent = await Promise.all(target.files.map((f) => f.text()));
    const original = await Promise.all(source.assets.map((a) => a.file.text()));
    expect(sent.sort()).toEqual(original.sort());
    expect(target.files.map((f) => f.type)).not.toContain("");
  });

  test("a failed media upload removes everything the import added", async () => {
    const { blob } = await exportProjectPackage({
      editor: fakeEditor({ project: sampleProject(), assets: sampleAssets() })
        .editor,
    });
    const target = fakeEditor({ failUploadAt: 2 });

    await expect(
      importProjectPackage({ editor: target.editor, file: blob }),
    ).rejects.toMatchObject({ code: "upload-failed" });

    expect(target.uploaded.length).toBeGreaterThan(0);
    expect(target.deleted.sort()).toEqual(
      target.uploaded.map((h) => h.id).sort(),
    );
    expect(target.stored.size).toBe(0);
  });

  test("a project that cannot be opened is removed again", async () => {
    const { blob } = await exportProjectPackage({
      editor: fakeEditor({ project: sampleProject(), assets: sampleAssets() })
        .editor,
    });
    const target = fakeEditor({ openFails: true });

    await expect(
      importProjectPackage({ editor: target.editor, file: blob }),
    ).rejects.toMatchObject({ code: "open-failed" });

    expect(target.deleted.sort()).toEqual(
      target.uploaded.map((h) => h.id).sort(),
    );
    expect(target.stored.size).toBe(0);
  });

  test("rejects packages it cannot trust", async () => {
    const { blob } = await exportProjectPackage({
      editor: fakeEditor({ project: sampleProject(), assets: sampleAssets() })
        .editor,
    });
    const codeOf = (file: Blob) =>
      readProjectPackage(file).then(
        () => "accepted",
        (error: { code?: string }) => error.code,
      );

    expect(await codeOf(blob)).toBe("accepted");
    expect(
      await codeOf(
        await writeStoredZip([{ name: "notes.txt", data: new Blob(["x"]) }]),
      ),
    ).toBe("not-a-package");
    expect(
      await codeOf(
        await repack(blob, (m) => ({ ...m, version: m.version + 1 })),
      ),
    ).toBe("unsupported-version");
    for (const path of [
      "../evil.mp4",
      "media/../evil.mp4",
      "media\\evil.mp4",
      "/media/1.mp4",
      "media/C:evil.mp4",
      "media/a/b.mp4",
    ]) {
      const hostile = await repack(blob, (m) => ({
        ...m,
        media: m.media.map((e, i) => (i === 0 ? { ...e, path } : e)),
      }));
      expect(await codeOf(hostile), path).toBe("invalid");
    }
    const withoutFile = await repack(blob, (m) => m, { dropFirstMedia: true });
    expect(await codeOf(withoutFile)).toBe("missing-media");
  });
});

// ---------------------------------------------------------------- fixtures

type Manifest = {
  version: number;
  media: { id: string; path: string; type: string; size: number }[];
};

// Rewrites a package's manifest (and optionally drops a media file) while
// keeping everything else byte-for-byte.
async function repack(
  pkg: Blob,
  edit: (manifest: Manifest) => Manifest,
  { dropFirstMedia = false } = {},
): Promise<Blob> {
  const entries = await readZip(pkg);
  const manifest = JSON.parse(
    await (await entries.get("manifest.json")!.read()).text(),
  ) as Manifest;
  const firstMedia = manifest.media[0].path;
  const files = [];
  for (const [name, entry] of entries) {
    if (dropFirstMedia && name === firstMedia) continue;
    const data =
      name === "manifest.json"
        ? new Blob([JSON.stringify(edit(manifest))])
        : await entry.read();
    files.push({ name, data });
  }
  return writeStoredZip(files);
}

function fakeEditor({
  project = null,
  assets = [],
  failUploadAt,
  openFails = false,
}: {
  project?: TProject | null;
  assets?: MediaAsset[];
  failUploadAt?: number;
  openFails?: boolean;
}) {
  const stored = new Map<string, { data: unknown }>();
  const uploaded: MediaHandle[] = [];
  const deleted: string[] = [];
  const files: File[] = [];
  let calls = 0;

  const editor = {
    project: {
      getActive: () => project,
      openProject: async ({ id }: { id: string }) => {
        if (openFails) return null;
        const row = stored.get(id);
        return row
          ? (deserializeProjectDocument(row.data)?.project ?? null)
          : null;
      },
    },
    media: { getAssets: () => assets },
    adapters: {
      mediaSource: {
        uploadLocalFile: async (file: File): Promise<MediaHandle> => {
          calls += 1;
          if (calls === failUploadAt) throw new Error("storage is full");
          files.push(file);
          const handle = { id: `host-${calls}`, kind: "video" } as MediaHandle;
          uploaded.push(handle);
          return handle;
        },
        deleteHandle: async (handle: MediaHandle) => {
          deleted.push(handle.id);
        },
      },
      projectStorage: {
        saveProject: async (row: { id: string; data: unknown }) => {
          stored.set(row.id, row);
        },
        deleteProject: async (id: string) => {
          stored.delete(id);
        },
      },
    },
  };

  return {
    editor: editor as unknown as EditorCore,
    project,
    assets,
    stored,
    uploaded,
    deleted,
    files,
  };
}

function sampleAssets(): MediaAsset[] {
  const file = (body: string, name: string, type: string) =>
    new File([body], name, { type, lastModified: 1 });
  return [
    {
      id: "m_voice",
      name: "voice.mp3",
      type: "audio",
      file: file("voice-bytes", "voice.mp3", "audio/mpeg"),
    },
    {
      id: "m_music",
      name: "music.wav",
      type: "audio",
      file: file("music-bytes", "music.wav", "audio/wav"),
    },
    {
      id: "m_logo",
      name: "logo.png",
      type: "image",
      file: file("logo-bytes", "logo.png", "image/png"),
      width: 64,
      height: 64,
    },
  ];
}

function sampleProject(): TProject {
  const scene = buildDefaultScene({ name: "Main scene", isMain: true });
  const audio = (id: string, mediaId: string): AudioTrack["elements"][number] =>
    ({
      id,
      type: "audio",
      sourceType: "upload",
      mediaId,
      name: mediaId,
      startTime: ZERO_MEDIA_TIME,
      duration: ZERO_MEDIA_TIME,
      trimStart: ZERO_MEDIA_TIME,
      trimEnd: ZERO_MEDIA_TIME,
      params: {},
    }) as AudioTrack["elements"][number];
  scene.tracks.audio = [
    {
      id: "track-audio",
      name: "Audio",
      type: "audio",
      muted: false,
      elements: [
        audio("e1", "m_voice"),
        audio("e2", "m_music"),
        audio("e3", "m_voice"),
      ],
    },
  ];
  const now = new Date("2026-07-01T10:00:00.000Z");
  return {
    metadata: {
      id: "proj-1",
      name: "Package me",
      duration: ZERO_MEDIA_TIME,
      createdAt: now,
      updatedAt: now,
    },
    scenes: [scene],
    currentSceneId: scene.id,
    settings: {
      fps: { numerator: 30, denominator: 1 } as never,
      canvasSize: { width: 1080, height: 1920 },
      background: { type: "color", color: "#000000" },
    },
    version: 1,
  };
}

function mediaIdsIn(project: TProject): string[] {
  const ids: string[] = [];
  const visit = (node: unknown): void => {
    if (Array.isArray(node)) return node.forEach(visit);
    if (!node || typeof node !== "object") return;
    for (const [key, value] of Object.entries(node)) {
      if (key === "mediaId" && typeof value === "string") ids.push(value);
      else visit(value);
    }
  };
  visit(project.scenes);
  return ids;
}
