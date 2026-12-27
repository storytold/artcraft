import type { MouseEvent as ReactMouseEvent } from "react";
import { describe, expect, it } from "vitest";

import {
  getElementLocalTime,
  resolveAnimationPathValueAtTime,
} from "../../../animation";
import { resolveOpacityAtTime } from "../../../animation/values";
import type { ScalarAnimationKey } from "../../../animation/types";
import { mediaTimeFromSeconds, ZERO_MEDIA_TIME } from "../../../wasm";
import { buildEmptyTrack } from "../../placement";
import { BASE_TIMELINE_PIXELS_PER_SECOND } from "../../scale";
import type { SceneTracks, VideoElement } from "../../types";
import { applyElementUpdate } from "../../update-pipeline";
import { ResizeController } from "../resize-controller";

const seconds = (value: number) => mediaTimeFromSeconds({ seconds: value });

// A 10 s clip at 10 s on the timeline, with 5 s of trimmed-off source on
// either side, that fades from 0 to 1 between two and six seconds in.
function buildFadingClip(): VideoElement {
  const key = (
    id: string,
    time: number,
    value: number,
  ): ScalarAnimationKey => ({
    id,
    time: seconds(time),
    value,
    segmentToNext: "linear",
    tangentMode: "flat",
  });
  return {
    id: "clip",
    type: "video",
    mediaId: "media",
    name: "Clip",
    startTime: seconds(10),
    duration: seconds(10),
    trimStart: seconds(5),
    trimEnd: seconds(5),
    sourceDuration: seconds(20),
    params: {},
    animations: { opacity: { keys: [key("in", 2, 0), key("out", 6, 1)] } },
  };
}

function dragLeftEdge({
  element,
  bySeconds,
}: {
  element: VideoElement;
  bySeconds: number;
}): VideoElement {
  const track = {
    ...buildEmptyTrack({ id: "overlay", type: "video" as const }),
    elements: [element],
  };
  const tracks: SceneTracks = {
    overlay: [track],
    main: buildEmptyTrack({ id: "main", type: "video" }),
    audio: [],
  };
  let resized = element;
  const controller = new ResizeController({
    configRef: {
      current: {
        zoomLevel: 1,
        snappingEnabled: false,
        isShiftHeld: () => false,
        getSceneTracks: () => tracks,
        getCurrentPlayheadTime: () => ZERO_MEDIA_TIME,
        getActiveProjectFps: () => ({ numerator: 30, denominator: 1 }),
        selectedElements: [],
        discardPreview: () => {},
        previewElements: () => {},
        commitElements: ([{ trackId, patch }]) => {
          resized = applyElementUpdate({
            element,
            patch,
            context: { tracks, trackId },
          }) as VideoElement;
        },
      },
    },
  });

  controller.onResizeStart({
    event: {
      clientX: 0,
      stopPropagation: () => {},
      preventDefault: () => {},
    } as ReactMouseEvent,
    element,
    track,
    side: "left",
  });
  document.dispatchEvent(
    new MouseEvent("mousemove", {
      clientX: bySeconds * BASE_TIMELINE_PIXELS_PER_SECOND,
    }),
  );
  document.dispatchEvent(new MouseEvent("mouseup"));
  return resized;
}

function opacityAt({
  element,
  timelineSeconds,
}: {
  element: VideoElement;
  timelineSeconds: number;
}) {
  return resolveOpacityAtTime({
    baseOpacity: 0.5,
    animations: element.animations,
    localTime: getElementLocalTime({
      timelineTime: seconds(timelineSeconds),
      elementStartTime: element.startTime,
      elementDuration: element.duration,
    }),
  });
}

function strokeAlignAt({
  element,
  timelineSeconds,
}: {
  element: VideoElement;
  timelineSeconds: number;
}) {
  return resolveAnimationPathValueAtTime({
    animations: element.animations,
    propertyPath: "params.strokeAlign",
    localTime: getElementLocalTime({
      timelineTime: seconds(timelineSeconds),
      elementStartTime: element.startTime,
      elementDuration: element.duration,
    }),
    fallbackValue: "center",
  });
}

const DRAGS = [
  { name: "cutting before the first keyframe", bySeconds: 1 },
  { name: "cutting between two keyframes", bySeconds: 4 },
  { name: "cutting after the last keyframe", bySeconds: 8 },
  { name: "extending the clip", bySeconds: -3 },
];

const getVisibleSeconds = ({ bySeconds }: { bySeconds: number }) =>
  [11.5, 14.5, 15, 16, 18.5, 19.9].filter(
    (timelineSeconds) => timelineSeconds >= 10 + bySeconds,
  );

describe("dragging the left edge of an animated clip", () => {
  it.each(DRAGS)("keeps the animation in place when $name", ({ bySeconds }) => {
    const element = buildFadingClip();
    const resized = dragLeftEdge({ element, bySeconds });

    expect(resized.startTime).toBe(seconds(10 + bySeconds));
    for (const timelineSeconds of getVisibleSeconds({ bySeconds })) {
      expect(opacityAt({ element: resized, timelineSeconds })).toBeCloseTo(
        opacityAt({ element, timelineSeconds }),
      );
    }
  });

  it.each(DRAGS)(
    "keeps a switched option in place when $name",
    ({ bySeconds }) => {
      const element: VideoElement = {
        ...buildFadingClip(),
        animations: {
          "params.strokeAlign": {
            keys: [
              { id: "in", time: seconds(2), value: "inside" },
              { id: "out", time: seconds(6), value: "outside" },
            ],
          },
        },
      };
      const resized = dragLeftEdge({ element, bySeconds });

      for (const timelineSeconds of getVisibleSeconds({ bySeconds })) {
        expect(strokeAlignAt({ element: resized, timelineSeconds })).toBe(
          strokeAlignAt({ element, timelineSeconds }),
        );
      }
    },
  );
});
