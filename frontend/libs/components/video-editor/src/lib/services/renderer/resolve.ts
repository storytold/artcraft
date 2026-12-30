import type { WrappedCanvas } from "mediabunny";
import { mediaTimeToSeconds, roundMediaTime } from "../../wasm";
import { getElementLocalTime } from "../../animation";
import { resolveEffectParamsAtTime } from "../../animation/effect-param-channel";
import {
  buildGaussianBlurPasses,
  intensityToSigma,
} from "../../effects/definitions/blur";
import { effectsRegistry, resolveEffectPasses } from "../../effects";
import type { Effect, EffectPass } from "../../effects/types";
import { getSourceTimeAtClipTime } from "../../retime";
import {
  DEFAULT_GRAPHIC_SOURCE_SIZE,
  resolveGraphicElementParamsAtTime,
} from "../../graphics";
import {
  buildTextBackgroundFromElement,
  getTextMeasurementContext,
  measureTextElement,
} from "../../text/measure-element";
import { resolveColorAtTime, resolveOpacityAtTime } from "../../animation/values";
import { resolveTransformAtTime } from "../../rendering/animation-values";
import { videoCache } from "../video-cache/service";
import type { CanvasRenderer } from "./canvas-renderer";
import type { AnyBaseNode } from "./nodes/base-node";
import {
  BlurBackgroundNode,
  type BackdropSource,
  type ResolvedBlurBackgroundNodeState,
} from "./nodes/blur-background-node";
import {
  EffectLayerNode,
  type ResolvedEffectLayerNodeState,
} from "./nodes/effect-layer-node";
import {
  GraphicNode,
  type ResolvedGraphicNodeState,
} from "./nodes/graphic-node";
import { ImageNode, loadImageSource } from "./nodes/image-node";
import { StickerNode, loadStickerSource } from "./nodes/sticker-node";
import { TextNode, type ResolvedTextNodeState } from "./nodes/text-node";
import { VideoNode } from "./nodes/video-node";
import type {
  ResolvedVisualNodeState,
  ResolvedVisualSourceNodeState,
  VisualNodeParams,
} from "./nodes/visual-node";

type VideoFrameRequest = { mediaId: string; file: File; time: number };

type ResolveContext = {
  renderer: CanvasRenderer;
  time: number;
  getVideoFrame: (request: VideoFrameRequest) => Promise<WrappedCanvas | null>;
};

export async function resolveRenderTree({
  node,
  renderer,
  time,
}: {
  node: AnyBaseNode;
  renderer: CanvasRenderer;
  time: number;
}): Promise<void> {
  await resolveNode({
    node,
    context: {
      renderer,
      time,
      getVideoFrame: createVideoFrameGetter(),
    },
  });
}

// One getter per rendered frame. Layers that show the same video at different
// times (picture in picture, a shifted duplicate) each get a reader of their
// own, so they neither replace each other's request nor seek back and forth.
// Layers that need the same moment (a blurred background) share one read.
function createVideoFrameGetter(): ResolveContext["getVideoFrame"] {
  const framesByMediaId = new Map<
    string,
    Map<number, Promise<WrappedCanvas | null>>
  >();

  return ({ mediaId, file, time }) => {
    const frames = framesByMediaId.get(mediaId) ?? new Map();
    framesByMediaId.set(mediaId, frames);

    const requested = frames.get(time);
    if (requested) return requested;

    const frame = videoCache.getFrameAt({
      mediaId,
      file,
      time,
      reader: frames.size,
    });
    frames.set(time, frame);
    return frame;
  };
}

async function resolveNode({
  node,
  context,
}: {
  node: AnyBaseNode;
  context: ResolveContext;
}): Promise<void> {
  if (node instanceof VideoNode) {
    node.resolved = await resolveVideoNode({ node, context });
  } else if (node instanceof ImageNode) {
    node.resolved = await resolveImageNode({ node, context });
  } else if (node instanceof StickerNode) {
    node.resolved = await resolveStickerNode({ node, context });
  } else if (node instanceof GraphicNode) {
    node.resolved = resolveGraphicNode({ node, context });
  } else if (node instanceof TextNode) {
    node.resolved = resolveTextNode({ node, context });
  } else if (node instanceof BlurBackgroundNode) {
    node.resolved = await resolveBlurBackgroundNode({ node, context });
  } else if (node instanceof EffectLayerNode) {
    node.resolved = resolveEffectLayerNode({ node, context });
  }

  await Promise.all(
    node.children.map((child) => resolveNode({ node: child, context })),
  );
}

function resolveEffectPassGroups({
  effects,
  animations,
  localTime,
  width,
  height,
}: {
  effects: Effect[] | undefined;
  animations: VisualNodeParams["animations"];
  localTime: number;
  width: number;
  height: number;
}): EffectPass[][] {
  return (effects ?? [])
    .filter((effect) => effect.enabled)
    .map((effect) => {
      const resolvedParams = resolveEffectParamsAtTime({
        effectId: effect.id,
        params: effect.params,
        animations,
        localTime,
      });
      const definition = effectsRegistry.get(effect.type);
      return resolveEffectPasses({
        definition,
        effectParams: resolvedParams,
        width,
        height,
      });
    });
}

function resolveVisualState({
  params,
  context,
  sourceWidth,
  sourceHeight,
}: {
  params: VisualNodeParams;
  context: ResolveContext;
  sourceWidth: number;
  sourceHeight: number;
}): ResolvedVisualNodeState | null {
  const clipTime = context.time - params.timeOffset;
  if (clipTime < 0 || clipTime >= params.duration) {
    return null;
  }

  const localTime = getElementLocalTime({
    timelineTime: context.time,
    elementStartTime: params.timeOffset,
    elementDuration: params.duration,
  });
  const transform = resolveTransformAtTime({
    baseTransform: params.transform,
    animations: params.animations,
    localTime,
  });
  const opacity = resolveOpacityAtTime({
    baseOpacity: params.opacity,
    animations: params.animations,
    localTime,
  });
  const containScale = Math.min(
    context.renderer.width / sourceWidth,
    context.renderer.height / sourceHeight,
  );
  const effectWidth = Math.round(
    Math.abs(sourceWidth * containScale * transform.scaleX),
  );
  const effectHeight = Math.round(
    Math.abs(sourceHeight * containScale * transform.scaleY),
  );

  return {
    localTime,
    transform,
    opacity,
    effectPasses: resolveEffectPassGroups({
      effects: params.effects,
      animations: params.animations,
      localTime,
      width: effectWidth,
      height: effectHeight,
    }),
  };
}

async function resolveVideoNode({
  node,
  context,
}: {
  node: VideoNode;
  context: ResolveContext;
}): Promise<ResolvedVisualSourceNodeState | null> {
  const clipTime = context.time - node.params.timeOffset;
  if (clipTime < 0 || clipTime >= node.params.duration) {
    return null;
  }

  const sourceTimeTicks =
    node.params.trimStart +
    getSourceTimeAtClipTime({
      clipTime,
      retime: node.params.retime,
    });
  const frame = await context.getVideoFrame({
    mediaId: node.params.mediaId,
    file: node.params.file,
    time: mediaTimeToSeconds({ time: roundMediaTime({ time: sourceTimeTicks }) }),
  });
  if (!frame) {
    return null;
  }

  const visualState = resolveVisualState({
    params: node.params,
    context,
    sourceWidth: frame.canvas.width,
    sourceHeight: frame.canvas.height,
  });
  if (!visualState) {
    return null;
  }

  return {
    ...visualState,
    source: frame.canvas,
    sourceWidth: frame.canvas.width,
    sourceHeight: frame.canvas.height,
  };
}

async function resolveImageNode({
  node,
  context,
}: {
  node: ImageNode;
  context: ResolveContext;
}): Promise<ResolvedVisualSourceNodeState | null> {
  const source = await loadImageSource({
    url: node.params.url,
    file: node.params.file,
    maxSourceSize: node.params.maxSourceSize,
  });
  const visualState = resolveVisualState({
    params: node.params,
    context,
    sourceWidth: source.width,
    sourceHeight: source.height,
  });
  if (!visualState) {
    return null;
  }

  return {
    ...visualState,
    source: source.source,
    sourceWidth: source.width,
    sourceHeight: source.height,
  };
}

async function resolveStickerNode({
  node,
  context,
}: {
  node: StickerNode;
  context: ResolveContext;
}): Promise<ResolvedVisualSourceNodeState | null> {
  const source = await loadStickerSource({ stickerId: node.params.stickerId });
  const sourceWidth = node.params.intrinsicWidth ?? source.width;
  const sourceHeight = node.params.intrinsicHeight ?? source.height;
  const visualState = resolveVisualState({
    params: node.params,
    context,
    sourceWidth,
    sourceHeight,
  });
  if (!visualState) {
    return null;
  }

  return {
    ...visualState,
    source: source.source,
    sourceWidth,
    sourceHeight,
  };
}

function resolveGraphicNode({
  node,
  context,
}: {
  node: GraphicNode;
  context: ResolveContext;
}): ResolvedGraphicNodeState | null {
  const visualState = resolveVisualState({
    params: node.params,
    context,
    sourceWidth: DEFAULT_GRAPHIC_SOURCE_SIZE,
    sourceHeight: DEFAULT_GRAPHIC_SOURCE_SIZE,
  });
  if (!visualState) {
    return null;
  }

  return {
    ...visualState,
    resolvedParams: resolveGraphicElementParamsAtTime({
      element: node.params,
      localTime: visualState.localTime,
    }),
  };
}

function resolveTextNode({
  node,
  context,
}: {
  node: TextNode;
  context: ResolveContext;
}): ResolvedTextNodeState | null {
  if (
    context.time < node.params.startTime ||
    context.time >= node.params.startTime + node.params.duration
  ) {
    return null;
  }

  const localTime = getElementLocalTime({
    timelineTime: context.time,
    elementStartTime: node.params.startTime,
    elementDuration: node.params.duration,
  });
  const background = buildTextBackgroundFromElement({ element: node.params });

  return {
    transform: resolveTransformAtTime({
      baseTransform: node.params.transform,
      animations: node.params.animations,
      localTime,
    }),
    opacity: resolveOpacityAtTime({
      baseOpacity: node.params.opacity,
      animations: node.params.animations,
      localTime,
    }),
    textColor: resolveColorAtTime({
      baseColor:
        typeof node.params.params.color === "string"
          ? node.params.params.color
          : "#ffffff",
      animations: node.params.animations,
      propertyPath: "color",
      localTime,
    }),
    backgroundColor: resolveColorAtTime({
      baseColor: background.color,
      animations: node.params.animations,
      propertyPath: "background.color",
      localTime,
    }),
    effectPasses: resolveEffectPassGroups({
      effects: node.params.effects,
      animations: node.params.animations,
      localTime,
      width: context.renderer.width,
      height: context.renderer.height,
    }),
    measuredText: measureTextElement({
      element: node.params,
      canvasHeight: node.params.canvasHeight,
      localTime,
      ctx: getTextMeasurementContext(),
    }),
  };
}

async function resolveBlurBackgroundNode({
  node,
  context,
}: {
  node: BlurBackgroundNode;
  context: ResolveContext;
}): Promise<ResolvedBlurBackgroundNodeState | null> {
  const clipTime = context.time - node.params.timeOffset;
  if (clipTime < 0 || clipTime >= node.params.duration) {
    return null;
  }

  const backdropSource = await resolveBackdropSource({ node, clipTime, context });
  if (!backdropSource) {
    return null;
  }

  return {
    backdropSource,
    passes: buildGaussianBlurPasses({
      sigmaX: intensityToSigma({
        intensity: node.params.blurIntensity,
        resolution: context.renderer.width,
        reference: 1920,
      }),
      sigmaY: intensityToSigma({
        intensity: node.params.blurIntensity,
        resolution: context.renderer.height,
        reference: 1080,
      }),
    }),
  };
}

async function resolveBackdropSource({
  node,
  clipTime,
  context,
}: {
  node: BlurBackgroundNode;
  clipTime: number;
  context: ResolveContext;
}): Promise<BackdropSource | null> {
  if (node.params.mediaType === "video") {
    const sourceTimeTicks =
      node.params.trimStart +
      getSourceTimeAtClipTime({
        clipTime,
        retime: node.params.retime,
      });
    const frame = await context.getVideoFrame({
      mediaId: node.params.mediaId,
      file: node.params.file,
      time: mediaTimeToSeconds({ time: roundMediaTime({ time: sourceTimeTicks }) }),
    });
    if (!frame) {
      return null;
    }

    return {
      source: frame.canvas,
      width: frame.canvas.width,
      height: frame.canvas.height,
    };
  }

  const source = await loadImageSource({
    url: node.params.url,
    file: node.params.file,
  });
  return {
    source: source.source,
    width: source.width,
    height: source.height,
  };
}

function resolveEffectLayerNode({
  node,
  context,
}: {
  node: EffectLayerNode;
  context: ResolveContext;
}): ResolvedEffectLayerNodeState | null {
  const time = context.time;
  if (
    time < node.params.timeOffset - 1e-6 ||
    time >= node.params.timeOffset + node.params.duration + 1e-6
  ) {
    return null;
  }

  const definition = effectsRegistry.get(node.params.effectType);
  const passes = resolveEffectPasses({
    definition,
    effectParams: node.params.effectParams,
    width: context.renderer.width,
    height: context.renderer.height,
  });
  if (passes.length === 0) {
    return null;
  }

  return {
    passes,
  };
}
