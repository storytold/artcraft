import { act, cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, Route, Routes } from "react-router-dom";
import type { VideoEditorAdapters } from "../../../adapters";
import { EditorCore } from "../../../core";
import { EditorProvider } from "../../../EditorProvider";
import { buildDefaultScene } from "../../../timeline/scenes";
import { ZERO_MEDIA_TIME } from "../../../wasm";
import { EditorHeader } from "../editor-header";

vi.mock("../export-button", () => ({ ExportButton: () => null }));

const saveProject = vi.fn();
const toastError = vi.fn();
const adapters = {
  projectStorage: { saveProject },
  toast: { error: toastError },
} as unknown as Partial<VideoEditorAdapters>;

function openProject() {
  EditorCore.initialize({ adapters: adapters as VideoEditorAdapters });
  const editor = EditorCore.getInstance();
  const scene = buildDefaultScene({ name: "Main scene", isMain: true });
  editor.project.setActiveProject({
    project: {
      metadata: {
        id: "project",
        name: "Project",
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

async function exitProject() {
  const user = userEvent.setup();
  act(() => screen.getByLabelText("Project menu").parentElement?.focus());
  await user.keyboard("{Enter}");
  await user.click(await screen.findByText("Exit project"));
}

afterEach(() => {
  cleanup();
  EditorCore.getInstance().save.stop();
  EditorCore.reset();
});

it("stays in the editor when the project can't be saved, and can exit later", async () => {
  const editor = openProject();
  render(
    <MemoryRouter initialEntries={["/editor"]}>
      <Routes>
        <Route
          path="/editor"
          element={
            <EditorProvider adapters={adapters}>
              <EditorHeader />
            </EditorProvider>
          }
        />
        <Route path="/projects" element="Project list" />
      </Routes>
    </MemoryRouter>,
  );

  saveProject.mockRejectedValueOnce(new Error("Disk full"));
  await exitProject();

  await vi.waitFor(() =>
    expect(toastError).toHaveBeenCalledWith("Failed to save project", {
      description: "Disk full",
    }),
  );
  expect(screen.queryByText("Project list")).toBeNull();
  expect(editor.project.getActive()).not.toBeNull();

  saveProject.mockResolvedValue(undefined);
  await exitProject();

  await screen.findByText("Project list");
  expect(editor.project.getActive()).toBeNull();
});
