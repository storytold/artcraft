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

function buildVideoScene({ rate }: { rate: number }) {
  const duration = mediaTimeFromSeconds({ seconds: 2 });
  const element = {
    id: "clip",
    type: "video",
    mediaId: "media",
    name: "Clip",
    startTime: ZERO_MEDIA_TIME,
    duration,
    trimStart: ZERO_MEDIA_TIME,
    trimEnd: ZERO_MEDIA_TIME,
    retime: { rate },
    params: {},
  } as VideoElement;
  const tracks: SceneTracks = {
    overlay: [],
    main: {
      ...buildEmptyTrack({ id: "main", type: "video" }),
      elements: [element],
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
    duration,
    background: { type: "color", color: "transparent" },
  });
}

async function shownFrames({ node }: { node: ReturnType<typeof buildScene> }) {
  const renderer = new CanvasRenderer({
    width: 640,
    height: 360,
    fps: { numerator: FPS, denominator: 1 },
  });
  const shown: number[] = [];
  for (let frame = 0; frame < 8; frame++) {
    await renderer.render({ node, time: (frame * TICKS_PER_SECOND) / FPS });
    shown.push([...gpu.frameByTextureId.values()][0]);
  }
  return shown;
}

describe("a sped-up video", () => {
  beforeEach(() => {
    vi.stubGlobal("OffscreenCanvas", FakeCanvas);
  });

  afterEach(() => {
    videoCache.clearAll();
    vi.unstubAllGlobals();
  });

  it("shows a new source frame in every rendered frame", async () => {
    const node = buildVideoScene({ rate: 3 });

    expect(await shownFrames({ node })).toEqual([0, 3, 6, 9, 12, 15, 18, 21]);
  });
});
