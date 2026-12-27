import { render } from "@testing-library/react";
import { beforeEach, expect, it, vi } from "vitest";
import { useSceneStore } from "@storyteller/ui-pagedraw";
import PageDraw from "./PageDraw";

type Handler = (event: { payload: { data: unknown } }) => Promise<void>;

const mocks = vi.hoisted(() => ({
  handlers: new Map<string, unknown>(),
}));

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async (name: string, handler: unknown) => {
    mocks.handlers.set(name, handler);
    return () => mocks.handlers.delete(name);
  }),
}));

// The canvas itself needs a real <canvas>; only the store and the page's own event wiring run here.
vi.mock("@storyteller/ui-pagedraw", async () => {
  const { create } = await import("zustand");
  type Pending = { id: string; count: number }[];
  return {
    PageDraw: () => null,
    useSceneStore: create<{
      pendingGenerations: Pending;
      historyImageBundles: unknown[];
      addHistoryImageBundle: (bundle: unknown) => void;
      resolvePendingGeneration: (id: string) => void;
    }>((set) => ({
      pendingGenerations: [],
      historyImageBundles: [],
      addHistoryImageBundle: (bundle) =>
        set((state) => ({ historyImageBundles: [...state.historyImageBundles, bundle] })),
      resolvePendingGeneration: (id) =>
        set((state) => ({ pendingGenerations: state.pendingGenerations.filter((p) => p.id !== id) })),
    })),
  };
});
vi.mock("./BaseImageSelector", () => ({ BaseImageSelector: () => null }));

// The page is unmounted while another tab is open; its generations finish then too.
beforeEach(() => {
  useSceneStore.setState({ pendingGenerations: [{ id: "mine", count: 1 }], historyImageBundles: [] });
  render(<PageDraw />).unmount();
});

const image = { media_token: "mf_1", cdn_url: "https://cdn/1.png" };

it.each([
  ["text_to_image_generation_complete_event", "generated_images"],
  ["image_edit_complete_event", "edited_images"],
])("shows the result reported by %s while another tab is open", async (name, imagesField) => {
  await emit(name, { [imagesField]: [image], maybe_frontend_subscriber_id: "mine" });

  const { historyImageBundles, pendingGenerations } = useSceneStore.getState();
  expect(historyImageBundles).toHaveLength(1);
  expect(historyImageBundles[0].images[0]).toMatchObject({ url: image.cdn_url, mediaToken: image.media_token });
  expect(pendingGenerations).toEqual([]);
});

it("ignores results of other pages", async () => {
  const name = "text_to_image_generation_complete_event";
  await emit(name, { generated_images: [image], maybe_frontend_subscriber_id: "another page" });
  await emit(name, { generated_images: [image] });

  const { historyImageBundles, pendingGenerations } = useSceneStore.getState();
  expect(historyImageBundles).toEqual([]);
  expect(pendingGenerations).toHaveLength(1);
});

const emit = async (name: string, data: unknown) => {
  await (mocks.handlers.get(name) as Handler | undefined)?.({ payload: { data } });
};
