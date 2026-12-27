import { afterEach, beforeEach, expect, it, vi } from "vitest";

import { anonymousAuthUser } from "../../adapters/default/anonymous-auth-user";
import { consoleToast } from "../../adapters/default/console-toast";
import { downloadExportSink } from "../../adapters/default/download-export-sink";
import { emptySoundsAdapter } from "../../adapters/default/empty-sounds-adapter";
import { EditorCore } from "../../core";
import { buildDefaultScene } from "../../timeline/scenes";
import { mediaTimeFromSeconds, ZERO_MEDIA_TIME } from "../../wasm";

// The GPU canvas and the encoder are replaced. Like mediabunny's, the fake
// encoder refuses odd frame sizes for H.264.

const output = vi.hoisted(() => ({ width: 0, height: 0 }));

vi.mock("opencut-wasm", async (importActual) => {
  const setSize = (width: number, height: number) =>
    Object.assign(output, { width, height });
  return {
    ...(await importActual<typeof import("opencut-wasm")>()),
    initCompositor: setSize,
    resizeCompositor: setSize,
    getCompositorCanvas: () => output,
    renderFrame: () => {},
  };
});

vi.mock("mediabunny", async (importActual) => ({
  ...(await importActual<typeof import("mediabunny")>()),
  CanvasSource: class {
    constructor(
      private canvas: { width: number; height: number },
      private config: { codec: string },
    ) {}
    async add() {
      const { width, height } = this.canvas;
      if (this.config.codec === "avc" && (width % 2 || height % 2)) {
        throw new Error(`The dimensions ${width}x${height} are not supported`);
      }
    }
    close() {}
  },
  Output: class {
    target = { buffer: new ArrayBuffer(1) };
    addVideoTrack() {}
    async start() {}
    async finalize() {}
  },
}));

beforeEach(() => {
  vi.stubGlobal(
    "OffscreenCanvas",
    class {
      getContext() {
        return {};
      }
    },
  );
  EditorCore.initialize({
    adapters: {
      projectStorage: {} as never,
      mediaSource: {} as never,
      authUser: anonymousAuthUser,
      exportSink: downloadExportSink,
      toast: consoleToast,
      soundsAdapter: emptySoundsAdapter,
      assetGallery: null,
    },
  });
});

afterEach(() => {
  EditorCore.reset();
  vi.unstubAllGlobals();
});

it("exports MP4 from a project with an odd canvas size", async () => {
  const editor = EditorCore.getInstance();
  const scene = buildDefaultScene({ name: "Main scene", isMain: true });
  scene.tracks.main.elements = [
    {
      id: "clip",
      type: "image",
      mediaId: "missing",
      name: "Clip",
      startTime: ZERO_MEDIA_TIME,
      duration: mediaTimeFromSeconds({ seconds: 0.1 }),
      trimStart: ZERO_MEDIA_TIME,
      trimEnd: ZERO_MEDIA_TIME,
      params: {},
    },
  ];
  editor.project.setActiveProject({
    project: {
      metadata: {
        id: "project",
        name: "Odd size",
        duration: ZERO_MEDIA_TIME,
        createdAt: new Date(),
        updatedAt: new Date(),
      },
      scenes: [scene],
      currentSceneId: scene.id,
      settings: {
        fps: { numerator: 30, denominator: 1 },
        canvasSize: { width: 1081, height: 607 },
        background: { type: "color", color: "transparent" },
      },
      version: 1,
    },
  });
  editor.scenes.initializeScenes({ scenes: [scene], currentSceneId: scene.id });

  const result = await editor.project.export({
    options: { format: "mp4", quality: "high" },
  });

  expect(result.error).toBeUndefined();
  expect(result.success).toBe(true);
  // At most one pixel is lost on either side.
  expect(1081 - output.width).toBeLessThanOrEqual(1);
  expect(607 - output.height).toBeLessThanOrEqual(1);
});
