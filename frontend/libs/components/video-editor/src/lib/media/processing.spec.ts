// @vitest-environment node
import { readFile } from "node:fs/promises";
import { expect, test, vi } from "vitest";
import { createLocalFileMediaSource } from "../adapters/default/local-file-media-source";
import { FPS_PRESETS } from "../fps/presets";
import { floatToFrameRate, frameRateToFloat } from "../fps/utils";
import * as mediaDecoder from "./mediabunny";
import { processMediaAssets } from "./processing";

test.each([
  { name: "ntsc-24", numerator: 24_000, denominator: 1_001, hasPreset: true },
  { name: "ntsc-30", numerator: 30_000, denominator: 1_001, hasPreset: true },
  { name: "ntsc-60", numerator: 60_000, denominator: 1_001, hasPreset: true },
  { name: "integer-30", numerator: 30, denominator: 1, hasPreset: true },
  // The previous whole-number policy for nonstandard measured rates remains.
  { name: "nonstandard-27.5", numerator: 28, denominator: 1, hasPreset: false },
])(
  "importing $name keeps the intended project rate",
  async ({ name, numerator, denominator, hasPreset }) => {
    const bytes = await readFile(
      new URL(`./fixtures/${name}.mp4`, import.meta.url),
    );
    const file = new File([bytes], name + ".mp4", { type: "video/mp4" });
    const mediaSource = createLocalFileMediaSource();
    const noop = () => {};

    // Run the real local-file import and demux path without an upload service.
    // Node has no video decoder for preview; the container metadata is still read.
    const [asset] = await processMediaAssets({
      files: [file],
      mediaSource,
      toast: { info: noop, success: noop, warning: noop, error: noop },
    });

    try {
      expect(asset?.fps).toBeDefined();
      const rate = floatToFrameRate(asset.fps!);
      expect(rate).toEqual({ numerator, denominator });

      if (hasPreset) {
        // The rate must still have a selectable representation in project settings.
        const preset = FPS_PRESETS.find(
          ({ value }) => value === String(frameRateToFloat(rate)),
        );
        expect(preset).toBeDefined();
        expect(floatToFrameRate(Number.parseFloat(preset!.value))).toEqual(
          rate,
        );
      }
    } finally {
      if (asset?.url) URL.revokeObjectURL(asset.url);
    }
  },
);

test("missing or nonpositive measured rates are not applied to a project", async () => {
  const bytes = await readFile(
    new URL("./fixtures/integer-30.mp4", import.meta.url),
  );
  const file = new File([bytes], "clip.mp4", { type: "video/mp4" });
  const decoder = vi.spyOn(mediaDecoder, "readVideoFile");
  const noop = () => {};

  try {
    // Only the unavailable-rate metadata is simulated; valid-rate tests
    // above use the actual demuxer and input files.
    for (const fps of [NaN, Infinity, -Infinity, 0, -1, 0.1]) {
      decoder.mockResolvedValue({
        duration: 4,
        width: 64,
        height: 64,
        fps,
        codec: "avc",
        hasAudio: false,
        canDecode: false,
        thumbnailUrl: null,
      });
      const [asset] = await processMediaAssets({
        files: [file],
        mediaSource: createLocalFileMediaSource(),
        toast: { info: noop, success: noop, warning: noop, error: noop },
      });
      try {
        expect(asset).toBeDefined();
        expect(asset.fps).toBeUndefined();
      } finally {
        if (asset?.url) URL.revokeObjectURL(asset.url);
      }
    }
  } finally {
    decoder.mockRestore();
  }
});
