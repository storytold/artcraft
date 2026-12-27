import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import type { MediaAsset } from "../../../media/types";
import { buildEmptyTrack } from "../../../timeline/placement";
import type { SceneTracks, VideoElement } from "../../../timeline/types";
import {
  mediaTimeFromSeconds,
  TICKS_PER_SECOND,
  ZERO_MEDIA_TIME,
} from "../../../wasm";
import { videoCache } from "../../video-cache";
import { CanvasRenderer } from "../canvas-renderer";
import { buildScene } from "../scene-builder";

// Decoding and the GPU are replaced, everything between them is real. The
// fake decoder does what mediabunny's CanvasSink does with a poolSize: it draws
// frame after frame into the same few canvases. The fake GPU remembers which
// source frame each texture was last uploaded with, so it knows what the user
// sees.

const FPS = 30;
const SOURCE_FRAME_COUNT = 300;

const gpu = vi.hoisted(() => ({ frameByTextureId: new Map<string, number>() }));

class FakeCanvas {
  frame = -1;
  constructor(
    public width: number,
    public height: number,
  ) {}
  getContext() {
    return {
      clearRect: () => {},
      drawImage: (source: FakeCanvas) => {
        this.frame = source.frame;
      },
    };
  }
}

vi.mock("mediabunny", async (importActual) => ({
  ...(await importActual<typeof import("mediabunny")>()),
  BlobSource: class {},
  Input: class {
    async getPrimaryVideoTrack() {
      return { canDecode: async () => true };
    }
    dispose() {}
  },
  CanvasSink: class {
    private pool: FakeCanvas[];
    private nextIndex = 0;
    constructor(_track: unknown, { poolSize }: { poolSize: number }) {
      this.pool = Array.from(
        { length: poolSize },
        () => new FakeCanvas(640, 360),
      );
    }
    async *canvases(startTime: number) {
      const firstFrame = Math.floor(startTime * FPS + 1e-6);
      for (let frame = firstFrame; frame < SOURCE_FRAME_COUNT; frame++) {
        const canvas = this.pool[this.nextIndex];
        this.nextIndex = (this.nextIndex + 1) % this.pool.length;
        canvas.frame = frame;
        yield { canvas, timestamp: frame / FPS, duration: 1 / FPS };
      }
    }
  },
}));

vi.mock("opencut-wasm", async (importActual) => ({
  ...(await importActual<typeof import("opencut-wasm")>()),
  initCompositor: () => {},
  resizeCompositor: () => {},
  getCompositorCanvas: () => ({}),
  renderFrame: () => {},
  releaseTexture: (id: string) => gpu.frameByTextureId.delete(id),
  uploadTexture: ({ id, source }: { id: string; source: FakeCanvas }) =>
    gpu.frameByTextureId.set(id, source.frame),
}));

function buildClip({ startSeconds }: { startSeconds: number }) {
  return {
    id: `clip-${startSeconds}`,
    type: "video",
    mediaId: "media",
    name: "Clip",
    startTime: mediaTimeFromSeconds({ seconds: startSeconds }),
    duration: mediaTimeFromSeconds({ seconds: 5 }),
    trimStart: ZERO_MEDIA_TIME,
    trimEnd: ZERO_MEDIA_TIME,
    params: {},
  } as VideoElement;
}

function buildVideoScene({
  overlayStarts,
  background,
}: {
  overlayStarts: number[];
  background: Parameters<typeof buildScene>[0]["background"];
}) {
  const tracks: SceneTracks = {
    overlay: overlayStarts.map((startSeconds) => ({
      ...buildEmptyTrack({ id: `overlay-${startSeconds}`, type: "video" }),
      elements: [buildClip({ startSeconds })],
    })),
    main: {
      ...buildEmptyTrack({ id: "main", type: "video" }),
      elements: [buildClip({ startSeconds: 0 })],
    },
    audio: [],
  };
  const asset = {
    id: "media",
    name: "clip.mp4",
    type: "video",
    file: new File([], "clip.mp4"),
    url: "blob:clip",
  } as MediaAsset;

  return buildScene({
    canvasSize: { width: 640, height: 360 },
    tracks,
    mediaAssets: [asset],
    duration: mediaTimeFromSeconds({ seconds: 5 }),
    background,
  });
}

// Source frame of every layer, bottom to top, for four frames from 2s on.
async function shownFrames({ node }: { node: ReturnType<typeof buildScene> }) {
  const renderer = new CanvasRenderer({
    width: 640,
    height: 360,
    fps: { numerator: FPS, denominator: 1 },
  });
  const shown: number[][] = [];
  for (let frame = 2 * FPS; frame < 2 * FPS + 4; frame++) {
    await renderer.render({ node, time: (frame * TICKS_PER_SECOND) / FPS });
    shown.push([...gpu.frameByTextureId.values()]);
  }
  return shown;
}

describe("several layers that show the same video", () => {
  beforeEach(() => {
    vi.stubGlobal("OffscreenCanvas", FakeCanvas);
  });

  afterEach(() => {
    videoCache.clearAll();
    vi.unstubAllGlobals();
  });

  it("each show their own moment of it", async () => {
    const node = buildVideoScene({
      overlayStarts: [1],
      background: { type: "color", color: "transparent" },
    });

    expect(await shownFrames({ node })).toEqual([
      [60, 30],
      [61, 31],
      [62, 32],
      [63, 33],
    ]);
  });

  it("show the same frame when one of them is the blurred background", async () => {
    const node = buildVideoScene({
      overlayStarts: [],
      background: { type: "blur", blurIntensity: 20 },
    });

    expect(await shownFrames({ node })).toEqual([
      [60, 60],
      [61, 61],
      [62, 62],
      [63, 63],
    ]);
  });
});

describe("videoCache", () => {
  it("reads and clears a video without a reader number", async () => {
    const file = new File([], "clip.mp4");
    const frame = await videoCache.getFrameAt({
      mediaId: "media",
      file,
      time: 2,
    });

    expect(frame?.timestamp).toBe(2);
    expect(videoCache.getStats().totalSinks).toBe(1);

    videoCache.clearAll();
    expect(videoCache.getStats().totalSinks).toBe(0);
  });
});
