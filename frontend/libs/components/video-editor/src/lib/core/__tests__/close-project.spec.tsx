import { act, cleanup, renderHook } from "@testing-library/react";
import type { VideoEditorAdapters } from "../../adapters";
import { EditorProvider } from "../../EditorProvider";
import { processMediaAssets } from "../../media/processing";
import type { MediaAsset } from "../../media/types";
import { usePasteMedia } from "../../media/use-paste-media";
import { buildDefaultScene } from "../../timeline/scenes";
import { ZERO_MEDIA_TIME } from "../../wasm";
import { EditorCore } from "../index";

// Decoding needs a browser.
vi.mock("../../media/processing", () => ({ processMediaAssets: vi.fn() }));

const saveProject = vi.fn();
const toast = { info: vi.fn(), success: vi.fn(), warning: vi.fn() };
const adapters = {
  projectStorage: { saveProject },
  toast,
} as unknown as Partial<VideoEditorAdapters>;

const IMAGE: MediaAsset = {
  id: "image",
  name: "photo.png",
  type: "image",
  file: new File([], "photo.png", { type: "image/png" }),
};

function openProject({ id }: { id: string }) {
  const editor = EditorCore.getInstance();
  const scene = buildDefaultScene({ name: "Main scene", isMain: true });
  editor.project.setActiveProject({
    project: {
      metadata: {
        id,
        name: id,
        duration: ZERO_MEDIA_TIME,
        createdAt: new Date(),
        updatedAt: new Date(),
      },
      scenes: [scene],
      currentSceneId: scene.id,
      settings: {
        fps: { numerator: 30, denominator: 1 },
        canvasSize: { width: 1920, height: 1080 },
        background: { type: "color", color: "#000000" },
      },
      version: 1,
    },
  });
  editor.scenes.initializeScenes({
    scenes: [scene],
    currentSceneId: scene.id,
  });
  return editor;
}

function pasteImage() {
  const event = new Event("paste", { cancelable: true });
  Object.assign(event, {
    clipboardData: {
      items: [
        { kind: "file", type: "image/png", getAsFile: () => IMAGE.file },
      ],
    },
  });
  window.dispatchEvent(event);
}

beforeEach(() => {
  vi.clearAllMocks();
  saveProject.mockResolvedValue(undefined);
  EditorCore.initialize({ adapters: adapters as VideoEditorAdapters });
});

afterEach(() => {
  cleanup();
  EditorCore.getInstance().save.stop();
  EditorCore.reset();
});

describe("an import that finishes after its project was closed", () => {
  it("does not add the file to the media of the next project", async () => {
    const editor = openProject({ id: "first" });
    editor.project.closeProject();
    openProject({ id: "second" });

    const late = await editor.media.addMediaAsset({
      projectId: "first",
      asset: IMAGE,
    });

    expect(late).toBeNull();
    expect(editor.media.getAssets()).toEqual([]);
    await editor.media.addMediaAsset({ projectId: "second", asset: IMAGE });
    expect(editor.media.getAssets()).toEqual([IMAGE]);
  });

  it.each([
    { name: "keeps a pasted file out of the next project", closed: true },
    { name: "adds a pasted file while the project is open", closed: false },
  ])("$name", async ({ closed }) => {
    const editor = openProject({ id: "first" });
    let finishDecoding = () => {};
    vi.mocked(processMediaAssets).mockReturnValue(
      new Promise((resolve) => {
        finishDecoding = () => resolve([IMAGE]);
      }),
    );
    renderHook(() => usePasteMedia(), {
      wrapper: ({ children }) => (
        <EditorProvider adapters={adapters}>{children}</EditorProvider>
      ),
    });

    pasteImage();
    await vi.waitFor(() => expect(processMediaAssets).toHaveBeenCalled());
    if (closed) {
      editor.project.closeProject();
      openProject({ id: "second" });
    }
    await act(async () => finishDecoding());

    await vi.waitFor(() =>
      expect(closed ? toast.warning : toast.success).toHaveBeenCalled(),
    );
    expect(editor.media.getAssets()).toHaveLength(closed ? 0 : 1);
  });
});

describe("saving before a project is closed", () => {
  it("includes an edit made while an earlier save is running", async () => {
    const editor = openProject({ id: "first" });
    let finishFirstSave = () => {};
    saveProject.mockReturnValueOnce(
      new Promise<void>((resolve) => {
        finishFirstSave = resolve;
      }),
    );
    const firstSave = editor.save.flush();
    await editor.media.addMediaAsset({ projectId: "first", asset: IMAGE });

    const exit = editor.project.prepareExit();
    finishFirstSave();
    await Promise.all([firstSave, exit]);

    expect(saveProject).toHaveBeenCalledTimes(2);
    expect(JSON.stringify(saveProject.mock.calls[1])).toContain("photo.png");
  });

  it("reports a failure when the save that was running fails too", async () => {
    const editor = openProject({ id: "first" });
    saveProject.mockRejectedValue(new Error("Disk full"));
    const firstSave = editor.save.flush();

    await Promise.all([
      expect(firstSave).rejects.toThrow("Disk full"),
      expect(editor.project.prepareExit()).rejects.toThrow("Disk full"),
    ]);
  });
});
