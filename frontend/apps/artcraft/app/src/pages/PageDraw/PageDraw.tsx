import { useMemo } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  PageDraw as PageDrawLib,
  useSceneStore,
  type PageDrawAdapter,
  type BaseSelectorImage,
  type ImageBundle,
} from "@storyteller/ui-pagedraw";
import {
  GenerateImage,
  GenerateImageRequest,
  EnqueueImageBgRemoval,
  type CanvasBgRemovedEvent,
} from "@storyteller/tauri-api";
import { CommonAspectRatio, CommonResolution } from "@storyteller/model-list";
import type {
  BasicEventWrapper,
  ImageEditCompleteEvent,
  TextToImageGenerationCompleteEvent,
} from "@storyteller/tauri-events";
import { UploadImageMedia } from "@storyteller/api";
import { BaseImageSelector } from "./BaseImageSelector";

// ─── Aspect ratio / resolution mappers ────────────────────────────────────────
const mapAspectRatio = (ratio?: string): CommonAspectRatio | undefined => {
  switch (ratio) {
    case "auto":   return CommonAspectRatio.Auto;
    case "wide":   return CommonAspectRatio.Wide;
    case "tall":   return CommonAspectRatio.Tall;
    case "square": return CommonAspectRatio.Square;
    default:       return undefined;
  }
};

const mapResolution = (res?: string): CommonResolution | undefined => {
  switch (res) {
    case "1k": return CommonResolution.OneK;
    case "2k": return CommonResolution.TwoK;
    case "4k": return CommonResolution.FourK;
    default:   return undefined;
  }
};

// ─── Tauri event bridges ───────────────────────────────────────────────────────
// These listeners wire Tauri backend events into the shared Zustand store.
// They live here so the lib itself has no Tauri imports, and at module level
// because this page is unmounted while another tab is open.
const tauriListeners: Promise<UnlistenFn>[] = [];
const onTauriEvent = <T,>(name: string, handler: (event: T) => Promise<void>) => {
  tauriListeners.push(
    listen<BasicEventWrapper<T>>(name, (event) => handler(event.payload.data)),
  );
};

const bridgeTauriEvents = () => {
  // When a bg-removal job completes, update the node in the canvas store.
  onTauriEvent<CanvasBgRemovedEvent>("canvas_bg_removed_event", async (event) => {
    const nodeId = event.maybe_frontend_subscriber_id;
    if (!nodeId) {
      console.error("No node ID received from background removal event");
      return;
    }
    useSceneStore
      .getState()
      .finishRemoveBackground(nodeId, event.media_token, event.image_cdn_url);
  });

  // The unified `generate_image` Tauri command emits
  // `text_to_image_generation_complete_event` for a plain text-to-image or an
  // edit, and `image_edit_complete_event` for an inpaint. We filter on
  // `frontend_subscriber_id` so PageDraw only resolves placeholders it
  // enqueued itself — other pages (Angles, etc.) ignore subscriber IDs they
  // don't own. The canvas always sends one, so a result without it, like one
  // from the 3D page, isn't ours.
  const addResult = async (event: TextToImageGenerationCompleteEvent) => {
    const store = useSceneStore.getState();
    const subscriberId = event.maybe_frontend_subscriber_id;
    if (
      !subscriberId ||
      !store.pendingGenerations.some((p) => p.id === subscriberId)
    ) {
      return;
    }

    const newBundle: ImageBundle = {
      images: event.generated_images.map(
        (img) =>
          ({
            url: img.cdn_url,
            mediaToken: img.media_token,
            thumbnailUrlTemplate: img.maybe_thumbnail_template,
            fullImageUrl: img.cdn_url,
          }) as BaseSelectorImage,
      ),
    };

    store.addHistoryImageBundle(newBundle);
    store.resolvePendingGeneration(subscriberId);
  };
  onTauriEvent("text_to_image_generation_complete_event", addResult);
  onTauriEvent<ImageEditCompleteEvent>("image_edit_complete_event", ({ edited_images, ...event }) =>
    addResult({ ...event, generated_images: edited_images }),
  );
};
bridgeTauriEvents();

// In development, a hot update runs this module again. Without this, each one
// would leave another set of listeners behind.
import.meta.hot?.dispose(() => {
  tauriListeners.forEach((listener) => void listener.then((unlisten) => unlisten()));
});

// ─── TauriPageDrawAdapter ──────────────────────────────────────────────────────
const useTauriAdapter = (): PageDrawAdapter => {
  return useMemo<PageDrawAdapter>(
    () => ({
      enqueueEditImage: async (req) => {
        const request: GenerateImageRequest = {
          model: req.model,
          canvas_image_media_token: req.canvasImageMediaToken,
          image_media_tokens: req.imageMediaTokens,
          prompt: req.prompt,
          enable_system_prompt:
            typeof req.disableSystemPrompt === "boolean"
              ? !req.disableSystemPrompt
              : undefined,
          batch_size: req.imageCount,
          aspect_ratio: mapAspectRatio(req.aspectRatio),
          resolution: mapResolution(req.imageResolution),
          frontend_caller: req.frontendCaller,
          frontend_subscriber_id: req.frontendSubscriberId,
        };
        if (req.provider) request.provider = req.provider;
        return GenerateImage(request);
      },

      enqueueInpaint: async (req) => {
        const request: GenerateImageRequest = {
          model: req.model,
          image_media_tokens: req.imageMediaToken ? [req.imageMediaToken] : undefined,
          inpainting_mask_image_raw_bytes: req.maskImageRawBytes,
          prompt: req.prompt,
          batch_size: req.imageCount,
          frontend_caller: req.frontendCaller,
          frontend_subscriber_id: req.frontendSubscriberId,
        };
        if (req.provider) request.provider = req.provider;
        return GenerateImage(request);
      },

      enqueueBgRemoval: async (base64Image, nodeId) => {
        await EnqueueImageBgRemoval({
          base64_image: base64Image,
          frontend_caller: "image_editor",
          frontend_subscriber_id: nodeId,
        });
      },

      uploadImage: UploadImageMedia,

      onEnqueueMeta: (meta) => (window as any).__storeTaskEnqueueMeta?.(meta),

      renderBaseImageSelector: ({ onImageSelect, showLoading }) => (
        <BaseImageSelector
          onImageSelect={onImageSelect}
          showLoading={showLoading}
        />
      ),
    }),
    [],
  );
};

// ─── PageDraw wrapper ──────────────────────────────────────────────────────────
const PageDraw = () => {
  const adapter = useTauriAdapter();
  return <PageDrawLib adapter={adapter} />;
};

export default PageDraw;
