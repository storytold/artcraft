import { EditorCore } from "../../../core";
import { Command, type CommandResult } from "../../base-command";
import {
  buildSeparatedAudioElement,
  canExtractSourceAudio,
  isSourceAudioSeparated,
} from "../../../timeline/audio-separation";
import {
  applyPlacement,
  resolveTrackPlacement,
} from "../../../timeline/placement";
import { updateElementInSceneTracks } from "../../../timeline/track-element-update";
import type {
  SceneTracks,
  TimelineElement,
  VideoElement,
} from "../../../timeline/types";
import { generateUUID } from "../../../utils/id";

export class ToggleSourceAudioSeparationCommand extends Command {
  private sceneId: string | undefined;
  private savedState: SceneTracks | null = null;
  private toggledState: SceneTracks | null = null;

  constructor(
    private readonly params: {
      trackId: string;
      elementId: string;
    },
  ) {
    super();
  }

  execute(): CommandResult | undefined {
    const editor = EditorCore.getInstance();
    const scene = editor.scenes.getActiveScene();
    this.sceneId = scene.id;
    this.savedState = scene.tracks;

    const sourceTrack = [
      ...this.savedState.overlay,
      this.savedState.main,
      ...this.savedState.audio,
    ].find((track) => track.id === this.params.trackId);
    if (!sourceTrack) {
      return;
    }
    const sourceElement = sourceTrack.elements.find(
      (element) => element.id === this.params.elementId,
    ) as TimelineElement | undefined;
    if (!sourceElement || sourceElement.type !== "video") {
      return;
    }
    const videoElement: VideoElement = sourceElement;

    if (isSourceAudioSeparated({ element: videoElement })) {
      this.toggledState = updateSourceAudioEnabled({
        tracks: this.savedState,
        trackId: this.params.trackId,
        elementId: this.params.elementId,
        isSourceAudioEnabled: true,
      });
      return this.redo();
    }

    const mediaAsset = editor.media
      .getAssets()
      .find((asset) => asset.id === videoElement.mediaId);
    if (!canExtractSourceAudio(videoElement, mediaAsset)) {
      return;
    }
    if (videoElement.duration <= 0) {
      return;
    }

    const separatedAudioElement = {
      ...buildSeparatedAudioElement({
        sourceElement: videoElement,
      }),
      id: generateUUID(),
    };
    const placementResult = resolveTrackPlacement({
      tracks: this.savedState,
      trackType: "audio",
      timeSpans: [
        {
          startTime: separatedAudioElement.startTime,
          duration: separatedAudioElement.duration,
        },
      ],
      strategy: { type: "firstAvailable" },
    });
    if (!placementResult) {
      return;
    }
    const appliedPlacement = applyPlacement({
      tracks: this.savedState,
      placementResult,
      elements: [separatedAudioElement],
    });
    if (!appliedPlacement) {
      return;
    }

    this.toggledState = updateSourceAudioEnabled({
      tracks: appliedPlacement.updatedTracks,
      trackId: this.params.trackId,
      elementId: this.params.elementId,
      isSourceAudioEnabled: false,
    });
    return this.redo();
  }

  // Running execute() again would give the audio clip another id than the one
  // the later commands in the history refer to.
  redo(): CommandResult | undefined {
    if (!this.toggledState) return undefined;

    EditorCore.getInstance().timeline.updateTracks(this.toggledState, {
      sceneId: this.sceneId,
    });
    return undefined;
  }

  undo(): void {
    if (!this.savedState) {
      return;
    }

    const editor = EditorCore.getInstance();
    editor.timeline.updateTracks(this.savedState, { sceneId: this.sceneId });
  }
}

function updateSourceAudioEnabled({
  tracks,
  trackId,
  elementId,
  isSourceAudioEnabled,
}: {
  tracks: SceneTracks;
  trackId: string;
  elementId: string;
  isSourceAudioEnabled: boolean;
}): SceneTracks {
  return updateElementInSceneTracks({
    tracks,
    trackId,
    elementId,
    elementPredicate: (element): element is VideoElement =>
      element.type === "video",
    update: (element) => ({
      ...element,
      isSourceAudioEnabled,
    }),
  });
}
