import { cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import {
  EditorCore,
  mediaTimeFromSeconds,
  ZERO_MEDIA_TIME,
} from "@storyteller/ui-video-editor";

import { PageVideoEditor } from ".";

// The editor core is real. Its panels and the adapters that talk to Tauri are
// not part of what is tested here.
vi.mock("@storyteller/ui-video-editor", async (importActual) => ({
  ...(await importActual<typeof import("@storyteller/ui-video-editor")>()),
  createDefaultAdapters: () => ({}),
  VideoEditor: () => null,
}));
vi.mock("./adapters/toast-adapter", () => ({ tauriToastAdapter: {} }));
vi.mock("./adapters/auth-user-adapter", () => ({ tauriAuthUserAdapter: {} }));
vi.mock("./adapters/media-source-adapter", () => ({
  tauriMediaSourceAdapter: {},
}));
vi.mock("./adapters/export-sink-adapter", () => ({
  tauriExportSinkAdapter: {},
}));
vi.mock("./adapters/asset-gallery-adapter", () => {
  const adapter = {};
  return {
    useTauriAssetGalleryAdapter: () => ({ adapter, modal: null }),
  };
});

afterEach(() => {
  cleanup();
  EditorCore.reset();
});

it("keeps the timeline when the user leaves the tab and comes back", async () => {
  const firstVisit = render(<PageVideoEditor />);
  await waitFor(() =>
    expect(EditorCore.getInstance().project.getActive()).not.toBeNull(),
  );
  const editor = EditorCore.getInstance();
  // Autosave writes to IndexedDB, which jsdom does not have.
  editor.save.stop();
  editor.timeline.insertElement({
    element: {
      type: "text",
      name: "Title",
      startTime: ZERO_MEDIA_TIME,
      duration: mediaTimeFromSeconds({ seconds: 5 }),
      trimStart: ZERO_MEDIA_TIME,
      trimEnd: ZERO_MEDIA_TIME,
      params: { content: "Title" },
    },
    placement: { mode: "auto" },
  });
  const tracks = editor.scenes.getActiveScene().tracks;
  expect(tracks.overlay).toHaveLength(1);

  firstVisit.unmount();
  render(<PageVideoEditor />);

  expect(editor.scenes.getActiveScene().tracks).toEqual(tracks);
});
