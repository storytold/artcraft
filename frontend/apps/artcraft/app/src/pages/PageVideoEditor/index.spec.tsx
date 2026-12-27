import { act, cleanup, render, waitFor } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import {
  type AuthUser,
  EditorCore,
  mediaTimeFromSeconds,
  ZERO_MEDIA_TIME,
} from "@storyteller/ui-video-editor";

import { PageVideoEditor } from ".";

const auth = vi.hoisted(() => ({
  user: null as AuthUser | null,
  listeners: new Set<(user: AuthUser | null) => void>(),
}));
const saveProject = vi.hoisted(() => vi.fn(async () => {}));

// The editor core is real. Its panels and the adapters that talk to Tauri are
// not part of what is tested here.
vi.mock("@storyteller/ui-video-editor", async (importActual) => ({
  ...(await importActual<typeof import("@storyteller/ui-video-editor")>()),
  createDefaultAdapters: () => ({ projectStorage: { saveProject } }),
  VideoEditor: () => null,
}));
vi.mock("./adapters/toast-adapter", () => ({ tauriToastAdapter: {} }));
vi.mock("./adapters/auth-user-adapter", () => ({
  tauriAuthUserAdapter: {
    currentUser: () => auth.user,
    subscribe: (listener: (user: AuthUser | null) => void) => {
      auth.listeners.add(listener);
      return () => auth.listeners.delete(listener);
    },
  },
}));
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

const ALICE = { id: "user_alice", displayName: "Alice" };
const BOB = { id: "user_bob", displayName: "Bob" };

function signIn(user: AuthUser | null) {
  auth.user = user;
  act(() => auth.listeners.forEach((listener) => listener(user)));
}

async function openTab() {
  const { unmount } = render(<PageVideoEditor />);
  await waitFor(() =>
    expect(EditorCore.getInstance().project.getActive()).not.toBeNull(),
  );
  return { editor: EditorCore.getInstance(), leaveTab: unmount };
}

function addTitle(editor: EditorCore) {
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
  return tracks;
}

beforeEach(() => {
  auth.user = null;
  saveProject.mockClear();
});

afterEach(() => {
  cleanup();
  EditorCore.getInstance().save.stop();
  EditorCore.reset();
});

it("keeps the timeline when the user leaves the tab and comes back", async () => {
  const { editor, leaveTab } = await openTab();
  const tracks = addTitle(editor);

  leaveTab();
  await openTab();

  expect(editor.scenes.getActiveScene().tracks).toEqual(tracks);
});

it("starts a new project when another account signs in away from the tab", async () => {
  auth.user = ALICE;
  const { editor, leaveTab } = await openTab();
  addTitle(editor);

  leaveTab();
  signIn(null);
  signIn(BOB);
  await openTab();

  expect(editor.scenes.getActiveScene().tracks.overlay).toHaveLength(0);
  expect(editor.command.canUndo()).toBe(false);
});

it("starts a new project when another account signs in on the tab", async () => {
  auth.user = ALICE;
  const { editor } = await openTab();
  addTitle(editor);

  signIn(null);
  signIn(BOB);

  expect(editor.scenes.getActiveScene().tracks.overlay).toHaveLength(0);
  expect(editor.command.canUndo()).toBe(false);
});

it("keeps the timeline when the same account signs in again", async () => {
  auth.user = ALICE;
  const { editor, leaveTab } = await openTab();
  const tracks = addTitle(editor);

  signIn(null);
  signIn(ALICE);
  leaveTab();
  signIn(null);
  await openTab();
  signIn(ALICE);

  expect(editor.scenes.getActiveScene().tracks).toEqual(tracks);
});

it("keeps a timeline that was started before signing in", async () => {
  const { editor } = await openTab();
  const tracks = addTitle(editor);

  signIn(ALICE);

  expect(editor.scenes.getActiveScene().tracks).toEqual(tracks);
});

it("autosaves the project that follows a closed one", async () => {
  const { editor, leaveTab } = await openTab();
  leaveTab();
  editor.project.closeProject();
  saveProject.mockClear();

  await openTab();
  addTitle(editor);

  await waitFor(() => expect(saveProject).toHaveBeenCalled(), {
    timeout: 3000,
  });
});
