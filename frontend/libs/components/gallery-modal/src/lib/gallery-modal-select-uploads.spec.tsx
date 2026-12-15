/// <reference types='vitest' />
import { fireEvent, render, screen } from "@testing-library/react";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";
import { useState } from "react";

// Regression tests for the "From Library" picker (#3124): in select mode the
// gallery reused the view-mode "Show uploads" preference (default off), so a
// picker opened with forceFilter="image"/"audio" rendered an empty grid for
// users whose library is mostly uploads — and in the Folders/Tags tabs the
// checkbox that would reveal them is not rendered at all.
//
// The first test mocks a list with one uploaded and one generated image; both
// must be visible in the picker.
//
// The second test covers the follow-up: a pick made inside a folder view must
// survive leaving that view. `handleUseSelected` used to resolve ids against
// the root grid and the *active* folder/tag groups only — empty once the view
// closes — so a selected upload that is not on the loaded root page was
// silently dropped from "Use selected".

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

// Folder/tag media lists use the lean wire shape (`is_user_upload`), unlike
// the root list shape above (`origin_category`).
const folderUploadedImage = {
  token: "uploaded-image-token",
  media_class: "image",
  is_user_upload: true,
  maybe_title: "Uploaded character sheet",
  created_at: "2026-12-01T10:00:00Z",
  media_links: {
    cdn_url: "https://example.com/uploaded.png",
  },
};

const theFolder = {
  token: "folder-token",
  name: "Reference art",
  is_orphaned: false,
  maybe_parent_folder_token: null,
  has_star: false,
  last_media_thumbnails: [],
};

// Per-test fixtures, so each test controls exactly what the lists return.
let rootMediaFiles: unknown[] = [];
let folderMediaFiles: unknown[] = [];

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
        data: rootMediaFiles,
        pagination: { current: 0, total_page_count: 1 },
      };
    }
  },
  MediaFilesApi: class {},
  FoldersApi: class {
    async ListAllFolders() {
      return { success: true, data: [theFolder], pagination: {} };
    }
    async ListFolderMediaFiles() {
      return { success: true, data: folderMediaFiles, pagination: {} };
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

/** Selection state lives with the caller in select mode, so the test drives it
 *  the way a real picker page does. */
function SelectHarness({
  onUseSelected,
}: {
  onUseSelected: (items: unknown[]) => void;
}) {
  const [selected, setSelected] = useState<string[]>([]);
  return (
    <GalleryModal
      mode="select"
      isOpen={true}
      onClose={() => {}}
      forceFilter="image"
      maxSelections={4}
      selectedItemIds={selected}
      onSelectItem={(id: string) =>
        setSelected((prev) =>
          prev.includes(id) ? prev.filter((x) => x !== id) : [...prev, id],
        )
      }
      onUseSelected={onUseSelected as never}
    />
  );
}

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
    (globalThis as Record<string, unknown>).ResizeObserver = MockResizeObserver;
    Element.prototype.scrollIntoView = () => {};
  });

  beforeEach(() => {
    rootMediaFiles = [];
    folderMediaFiles = [];
  });

  it("shows uploaded images in an image picker", async () => {
    rootMediaFiles = [uploadedImage, generatedImage];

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
    expect(await screen.findByLabelText("Generated still")).toBeTruthy();

    // The regression: the uploaded image must appear too, even though the
    // view-mode "Show uploads" preference is off by default.
    expect(
      await screen.findByLabelText("Uploaded character sheet"),
    ).toBeTruthy();
  });

  it("keeps a pick made in a folder view after returning to All Assets", async () => {
    // The upload exists only inside the folder — the root grid (and its
    // pagination) never carries it.
    rootMediaFiles = [generatedImage];
    folderMediaFiles = [folderUploadedImage];

    const onUseSelected = vi.fn();
    render(<SelectHarness onUseSelected={onUseSelected} />);

    // Enter the folder from the Folders tab.
    fireEvent.click(screen.getByRole("button", { name: "Folders" }));
    fireEvent.click(await screen.findByLabelText("Reference art"));

    // The uploaded image renders inside the folder view; pick it.
    fireEvent.click(await screen.findByLabelText("Uploaded character sheet"));

    // Step back to the root grid: the folder's groups go empty, only the
    // per-folder cache still holds the item. ("All Assets" also names an
    // inert sidebar filter chip; the tab button comes first in the DOM.)
    const allAssetsButtons = screen.getAllByRole("button", {
      name: "All Assets",
    });
    fireEvent.click(allAssetsButtons[0]);

    fireEvent.click(screen.getByRole("button", { name: "Use selected" }));

    expect(onUseSelected).toHaveBeenCalledTimes(1);
    const items = onUseSelected.mock.calls[0][0] as { id: string }[];
    expect(items.map((item) => item.id)).toEqual(["uploaded-image-token"]);
  });
});
