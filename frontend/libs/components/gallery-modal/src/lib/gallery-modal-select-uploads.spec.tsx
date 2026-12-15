/// <reference types='vitest' />
import { render, screen } from "@testing-library/react";
import { beforeAll, describe, expect, it, vi } from "vitest";

// Regression test for the "From Library" picker (#3124): in select mode the
// gallery reuses the view-mode "Show uploads" preference (default off), so a
// picker opened with forceFilter="image"/"audio" renders an empty grid for
// users whose library is mostly uploads — and in the Folders/Tags tabs the
// checkbox that would reveal them is not rendered at all.
//
// The mocked list returns one uploaded image and one generated image. Both
// must be visible in the picker.

const uploadedImage = {
  token: "uploaded-image-token",
  media_class: "image",
  origin_category: "upload",
  maybe_title: "Uploaded character sheet",
  created_at: "2026-12-01T10:00:00Z",
  media_links: {
    cdn_url: "https://example.com/uploaded.png",
  },
};

const generatedImage = {
  token: "generated-image-token",
  media_class: "image",
  origin_category: "generation",
  maybe_title: "Generated still",
  created_at: "2026-12-02T10:00:00Z",
  media_links: {
    cdn_url: "https://example.com/generated.png",
  },
};

vi.mock("@storyteller/api", () => ({
  FilterMediaClasses: {
    AUDIO: "audio",
    IMAGE: "image",
    VIDEO: "video",
    DIMENSIONAL: "dimensional",
    MESH: "mesh",
    SPLAT: "splat",
  },
  FilterMediaType: { SCENE_JSON: "scene_json" },
  UsersApi: class {
    async GetSession() {
      return { success: true, data: { user: { username: "tester" } } };
    }
  },
  GalleryModalApi: class {
    async listUserMediaFiles() {
      return {
        success: true,
        data: [uploadedImage, generatedImage],
        pagination: { current: 0, total_page_count: 1 },
      };
    }
  },
  MediaFilesApi: class {},
  FoldersApi: class {
    async ListAllFolders() {
      return { success: true, data: [], pagination: {} };
    }
  },
  TagsApi: class {
    async ListTags() {
      return { success: true, data: [], pagination: {} };
    }
  },
}));

vi.mock("@storyteller/ui-generation-list", () => ({
  usePrompts: () => new Map(),
  useMediaPromptTokens: () => new Map(),
}));

import GalleryModal from "./gallery-modal";

describe("GalleryModal select mode uploads", () => {
  beforeAll(() => {
    // jsdom has neither observer; the gallery grid needs both to mount items.
    class MockIntersectionObserver {
      observe() {}
      unobserve() {}
      disconnect() {}
      takeRecords() {
        return [];
      }
    }
    class MockResizeObserver {
      observe() {}
      unobserve() {}
      disconnect() {}
    }
    (globalThis as Record<string, unknown>).IntersectionObserver =
      MockIntersectionObserver;
    (globalThis as Record<string, unknown>).ResizeObserver =
      MockResizeObserver;
    Element.prototype.scrollIntoView = () => {};
  });

  it("shows uploaded images in an image picker", async () => {
    render(
      <GalleryModal
        mode="select"
        isOpen={true}
        onClose={() => {}}
        forceFilter="image"
        maxSelections={4}
        onSelectItem={() => {}}
        onUseSelected={() => {}}
      />,
    );

    // The generated image is the control: it must appear in the picker.
    expect(
      await screen.findByLabelText("Generated still"),
    ).toBeTruthy();

    // The regression: the uploaded image must appear too, even though the
    // view-mode "Show uploads" preference is off by default.
    expect(
      await screen.findByLabelText("Uploaded character sheet"),
    ).toBeTruthy();
  });
});
