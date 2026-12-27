import { afterEach, beforeEach, expect, it } from "vitest";

import { EditorCore } from "../../../core";
import type { MediaAsset } from "../../../media/types";
import { buildDefaultScene } from "../../../timeline/scenes";
import type { ElementRef, VideoElement } from "../../../timeline/types";
import { mediaTimeFromSeconds, ZERO_MEDIA_TIME } from "../../../wasm";

const seconds = (value: number) => mediaTimeFromSeconds({ seconds: value });

const CLIP: VideoElement = {
  id: "clip",
  type: "video",
  mediaId: "media",
  name: "Clip",
  startTime: ZERO_MEDIA_TIME,
  duration: seconds(5),
  trimStart: ZERO_MEDIA_TIME,
  trimEnd: ZERO_MEDIA_TIME,
  params: {},
};

let editor: EditorCore;
let clipRef: ElementRef;

beforeEach(() => {
  EditorCore.initialize({ adapters: {} as never });
  editor = EditorCore.getInstance();
  editor.save.stop();
  const scene = buildDefaultScene({ name: "Main scene", isMain: true });
  scene.tracks.main.elements = [CLIP];
  clipRef = { trackId: scene.tracks.main.id, elementId: CLIP.id };
  editor.scenes.initializeScenes({ scenes: [scene], currentSceneId: scene.id });
  editor.media.setAssets({
    assets: [
      {
        id: "media",
        name: "clip.mp4",
        type: "video",
        file: new File([], "clip.mp4"),
        hasAudio: true,
      } as MediaAsset,
    ],
  });
});

afterEach(() => {
  EditorCore.reset();
});

/** The one clip that was not there from the start. */
function findCreatedClip(): ElementRef {
  const { overlay, main, audio } = editor.scenes.getActiveScene().tracks;
  const created = [...overlay, main, ...audio].flatMap((track) =>
    track.elements
      .filter((element) => element.id !== CLIP.id)
      .map((element) => ({ trackId: track.id, elementId: element.id })),
  );
  expect(created).toHaveLength(1);
  return created[0];
}

const COPY_CASES = [
  {
    name: "pasting a clip",
    create: () => {
      editor.selection.setSelectedElements({ elements: [clipRef] });
      editor.clipboard.copy();
      editor.clipboard.paste({ time: seconds(1) });
    },
  },
  {
    name: "duplicating a clip",
    create: () => editor.timeline.duplicateElements({ elements: [clipRef] }),
  },
  {
    name: "extracting the audio of a clip",
    create: () => editor.timeline.toggleSourceAudioSeparation(clipRef),
  },
];

it.each([
  {
    name: "adding a title",
    create: () =>
      editor.timeline.insertElement({
        element: {
          type: "text",
          name: "Title",
          startTime: ZERO_MEDIA_TIME,
          duration: seconds(5),
          trimStart: ZERO_MEDIA_TIME,
          trimEnd: ZERO_MEDIA_TIME,
          params: { content: "Title" },
        },
        placement: { mode: "auto" },
      }),
  },
  ...COPY_CASES,
])("redoes a move that followed $name", ({ create }) => {
  create();
  const created = findCreatedClip();
  editor.timeline.moveElements({
    moves: [
      {
        sourceTrackId: created.trackId,
        targetTrackId: created.trackId,
        elementId: created.elementId,
        newStartTime: seconds(20),
      },
    ],
  });
  const tracks = editor.scenes.getActiveScene().tracks;

  editor.command.undo();
  editor.command.undo();
  editor.command.redo();
  editor.command.redo();

  expect(editor.scenes.getActiveScene().tracks).toEqual(tracks);
});

const SNAPSHOT_CASES = [
  ...COPY_CASES,
  {
    name: "restoring the extracted audio of a clip",
    create: () => {
      editor.timeline.toggleSourceAudioSeparation(clipRef);
      editor.timeline.toggleSourceAudioSeparation(clipRef);
    },
  },
];

const tracksOf = (sceneId: string) =>
  editor.scenes.getScenes().find((scene) => scene.id === sceneId)?.tracks;

it.each(SNAPSHOT_CASES)(
  "undoes and redoes $name in its own scene while another one is open",
  async ({ create }) => {
    const first = editor.scenes.getActiveScene();
    const second = buildDefaultScene({ name: "Second scene", isMain: false });
    editor.scenes.setScenes({ scenes: [first, second] });
    create();
    const created = tracksOf(first.id);
    await editor.scenes.switchToScene({ sceneId: second.id });

    while (editor.command.canUndo()) editor.command.undo();
    expect(tracksOf(first.id)).toEqual(first.tracks);
    expect(editor.scenes.getActiveScene()).toBe(second);

    editor.selection.clearSelection();
    while (editor.command.canRedo()) editor.command.redo();
    expect(tracksOf(first.id)).toEqual(created);
    expect(editor.scenes.getActiveScene()).toBe(second);
    expect(editor.selection.getSelectedElements()).toEqual([]);
  },
);

it.each(SNAPSHOT_CASES)(
  "leaves the open scene alone when the scene of $name is gone",
  ({ create }) => {
    create();
    const other = buildDefaultScene({ name: "Other scene", isMain: true });
    editor.scenes.setScenes({ scenes: [other], activeSceneId: other.id });

    while (editor.command.canUndo()) editor.command.undo();
    while (editor.command.canRedo()) editor.command.redo();

    expect(editor.scenes.getScenes()).toEqual([other]);
  },
);
