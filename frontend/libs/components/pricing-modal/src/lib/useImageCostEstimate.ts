import { useEffect, useState } from "react";
import { ModelPage } from "@storyteller/ui-model-selector";
import { Model, ImageModel } from "@storyteller/model-list";
import { GenerationProvider } from "@storyteller/api-enums";
import {
  usePromptImageStore,
  usePrompt2DStore,
  usePrompt3DStore,
  usePromptEditStore,
} from "@storyteller/ui-promptbox";
import {
  EstimateImageCost,
  isEstimateImageCostSuccess,
} from "@storyteller/tauri-api";
import { useCostBreakdownModalStore } from "./cost-breakdown-modal-store";
import {
  imageAspectRatioToCommonAspectRatio,
  stringToCommonQuality,
  stringToCommonVideoResolution,
} from "./convert/index.js";

const IMAGE_PAGES = new Set<ModelPage>([
  ModelPage.TextToImage,
  ModelPage.Canvas2D,
  ModelPage.Stage3D,
  ModelPage.ImageEditor,
  ModelPage.Angles,
]);

export function useImageCostEstimate(
  activePage: ModelPage,
  selectedModel: Model | null | undefined,
  selectedProvider: string | null | undefined,
): { isLoading: boolean } {
  const [isLoading, setIsLoading] = useState(false);
  const setEstimatedCreditsForPage = useCostBreakdownModalStore(
    (s) => s.setEstimatedCreditsForPage,
  );

  // TextToImage store
  const imageAspectRatio = usePromptImageStore((s) => s.commonAspectRatio);
  const imageResolution = usePromptImageStore((s) => s.commonResolution);
  const imageReferenceCount = usePromptImageStore(
    (s) => s.referenceImages.filter((image) => image.mediaToken).length,
  );
  const imageGenerationCount = usePromptImageStore((s) => s.generationCount);
  const imageQuality = usePromptImageStore((s) => s.commonQuality);

  // Canvas2D store
  const prompt2DAspectRatio = usePrompt2DStore((s) => s.aspectRatio);
  const prompt2DResolution = usePrompt2DStore((s) => s.resolution);
  const prompt2DReferenceCount = usePrompt2DStore(
    (s) => s.referenceImages.filter((image) => image.mediaToken).length,
  );
  const prompt2DGenerationCount = usePrompt2DStore((s) => s.generationCount);

  // Stage3D store
  const prompt3DAspectRatio = usePrompt3DStore((s) => s.aspectRatio);
  const prompt3DResolution = usePrompt3DStore((s) => s.resolution);
  const prompt3DReferenceCount = usePrompt3DStore(
    (s) => s.referenceImages.filter((image) => image.mediaToken).length,
  );

  // ImageEditor store
  const editAspectRatio = usePromptEditStore((s) => s.aspectRatio);
  const editResolution = usePromptEditStore((s) => s.resolution);
  const editReferenceCount = usePromptEditStore((s) => s.referenceImages.length);

  useEffect(() => {
    if (!IMAGE_PAGES.has(activePage) || !selectedModel) {
      setIsLoading(false);
      return;
    }

    const imageModel = selectedModel as ImageModel;
    let aspectRatioStr: string | undefined;
    let legacyAspectRatioStr: string | undefined;
    let resolutionStr: string | undefined;
    let qualityStr: string | undefined;
    let referenceImageCount = 0;
    let generationCount = 1;

    switch (activePage) {
      case ModelPage.TextToImage:
        // Match GenerateImage exactly; omitted values use the API defaults.
        aspectRatioStr = imageModel.supportsNewAspectRatio() ? imageAspectRatio : undefined;
        resolutionStr = imageModel.supportsNewResolution() ? imageResolution : undefined;
        qualityStr = imageModel.resolveQuality(imageQuality);
        referenceImageCount = imageModel.canUseImagePrompt ? imageReferenceCount : 0;
        generationCount = imageGenerationCount;
        break;
      case ModelPage.Canvas2D:
        legacyAspectRatioStr = prompt2DAspectRatio;
        resolutionStr = imageModel.canChangeResolution ? prompt2DResolution : undefined;
        referenceImageCount = prompt2DReferenceCount + 1;
        generationCount = prompt2DGenerationCount;
        break;
      case ModelPage.Stage3D:
        aspectRatioStr = prompt3DAspectRatio;
        resolutionStr = imageModel.canChangeResolution ? prompt3DResolution : undefined;
        referenceImageCount = prompt3DReferenceCount + 1;
        generationCount = 1;
        break;
      case ModelPage.ImageEditor:
        legacyAspectRatioStr = editAspectRatio;
        resolutionStr = editResolution;
        referenceImageCount = editReferenceCount + 1;
        generationCount = 1;
        break;
      case ModelPage.Angles:
        referenceImageCount = 1;
        generationCount = 1;
        break;
    }

    const commonAspectRatio = imageAspectRatioToCommonAspectRatio(
      aspectRatioStr,
      legacyAspectRatioStr,
    );
    const commonResolution =
      stringToCommonVideoResolution(resolutionStr);
    const commonQuality = stringToCommonQuality(qualityStr);
    const generationMode =
      referenceImageCount > 0
        ? { type: "image_edit" as const, count: referenceImageCount }
        : { type: "text_to_image" as const };

    const provider =
      (selectedProvider as GenerationProvider | null | undefined) ??
      GenerationProvider.Artcraft;

    let cancelled = false;
    setIsLoading(true);
    setEstimatedCreditsForPage(activePage, null);

    EstimateImageCost({
      model: selectedModel.tauriId,
      image_media_tokens: referenceImageCount ? Array.from({ length: referenceImageCount }, (_, i) => `mf_estimate_${i}`) : undefined,
      image_batch_count: generationCount,
      provider,
      generation_mode: generationMode,
      aspect_ratio: commonAspectRatio ?? undefined,
      resolution: commonResolution ?? undefined,
      quality: commonQuality ?? undefined,
    })
      .then((result) => {
        if (cancelled) return;
        if (isEstimateImageCostSuccess(result)) {
          setEstimatedCreditsForPage(activePage, result.payload.cost_in_credits ?? null);
        } else {
          setEstimatedCreditsForPage(activePage, null);
        }
      })
      .catch(() => {
        if (cancelled) return;
        setEstimatedCreditsForPage(activePage, null);
      })
      .finally(() => {
        if (!cancelled) setIsLoading(false);
      });
    return () => { cancelled = true; };
  }, [
    activePage,
    selectedModel,
    selectedProvider,
    imageAspectRatio,
    imageResolution,
    imageReferenceCount,
    imageGenerationCount,
    imageQuality,
    prompt2DAspectRatio,
    prompt2DResolution,
    prompt2DReferenceCount,
    prompt2DGenerationCount,
    prompt3DAspectRatio,
    prompt3DResolution,
    prompt3DReferenceCount,
    editAspectRatio,
    editResolution,
    editReferenceCount,
  ]);

  return { isLoading };
}
