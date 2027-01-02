import { formatTimecode } from "opencut-wasm";
import { expect, test } from "vitest";
import { frameRateToFloat } from "../fps/utils";
import { TICKS_PER_SECOND } from "../wasm";
import {
  formatRulerLabel,
  getRulerConfig,
  shouldShowLabel,
} from "./ruler-utils";

test.each([
  { fps: { numerator: 30_000, denominator: 1_001 }, zoomLevel: 1 },
  { fps: { numerator: 24_000, denominator: 1_001 }, zoomLevel: 3 },
  { fps: { numerator: 30_000, denominator: 1_001 }, zoomLevel: 3 },
  { fps: { numerator: 60_000, denominator: 1_001 }, zoomLevel: 3 },
  { fps: { numerator: 30, denominator: 1 }, zoomLevel: 3 },
])(
  "coarse ruler keeps whole-second labels and minor ticks at $fps",
  ({ fps, zoomLevel }) => {
    const { labelIntervalSeconds, tickIntervalSeconds, labelMode } =
      getRulerConfig({
        zoomLevel,
        fps,
      });

    expect(tickIntervalSeconds).toBeLessThan(labelIntervalSeconds);

    // Match the ruler's actual tick iteration. Each configured label time
    // must land on a rendered tick rather than being rounded in frame space.
    const labels: string[] = [];
    for (let index = 0; index * tickIntervalSeconds <= 12.0001; index++) {
      const time = index * tickIntervalSeconds;
      if (shouldShowLabel({ time, labelIntervalSeconds })) {
        labels.push(formatRulerLabel({ timeInSeconds: time, fps, labelMode }));
      }
    }

    const expected = [];
    for (let seconds = 0; seconds <= 12; seconds += labelIntervalSeconds) {
      expected.push(
        formatRulerLabel({ timeInSeconds: seconds, fps, labelMode }),
      );
    }
    expect(labels).toEqual(expected);
  },
);

test.each([
  { numerator: 24_000, denominator: 1_001 },
  { numerator: 30_000, denominator: 1_001 },
  { numerator: 60_000, denominator: 1_001 },
])(
  "fine ruler stays on frames and uses project timecode at $numerator/$denominator fps",
  (fps) => {
    const { labelIntervalSeconds, tickIntervalSeconds, labelMode } =
      getRulerConfig({
        zoomLevel: 10,
        fps,
      });

    const tickFrames = tickIntervalSeconds * frameRateToFloat(fps);
    expect(tickFrames).toBeCloseTo(Math.round(tickFrames));

    // Every visible label is absolute, even when the viewport begins far
    // into the project and no displayed tick has a zero frame field.
    for (const [start, end] of [
      fps.numerator === 60_000 ? [20, 22] : [50, 52],
      [60, 62],
      [0, 6],
      [120, 122],
      [178, 180],
      [3600, 3606],
    ]) {
      const labels: string[] = [];
      for (
        let index = Math.ceil(start / tickIntervalSeconds);
        index * tickIntervalSeconds <= end;
        index++
      ) {
        const time = index * tickIntervalSeconds;
        if (!shouldShowLabel({ time, labelIntervalSeconds })) continue;
        const label = formatRulerLabel({ timeInSeconds: time, fps, labelMode });
        const timecode = formatTimecode({
          time: Math.round(time * TICKS_PER_SECOND),
          format: "HH:MM:SS:FF",
          rate: fps,
        })!;
        const [hours, ...rest] = timecode.split(":");
        const expected =
          Number(hours) === 0
            ? rest.join(":")
            : [String(Number(hours)), ...rest].join(":");
        expect(label).toBe(expected);
        labels.push(label);
      }
      expect(labels.length).toBeGreaterThan(0);
      expect(new Set(labels).size).toBe(labels.length);
    }
  },
);

test("integer fine labels retain their compact frame-only convention", () => {
  const fps = { numerator: 30, denominator: 1 };
  const { labelIntervalSeconds, labelMode } = getRulerConfig({
    zoomLevel: 10,
    fps,
  });
  const labels = Array.from({ length: 4 }, (_, index) =>
    formatRulerLabel({
      timeInSeconds: index * labelIntervalSeconds,
      fps,
      labelMode,
    }),
  );
  expect(labels).toEqual(["00:00", "10f", "20f", "00:01"]);
});
