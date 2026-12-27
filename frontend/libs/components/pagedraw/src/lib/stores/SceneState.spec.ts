import { Node } from "../Node";
import { useSceneStore } from "./SceneState";

const RESULT_URL = "https://cdn/no-background.png";
const photo = new File(["photo"], "photo.png", { type: "image/png" });

// jsdom doesn't load images, so the test decides when one is ready.
let finishLoading: () => void;
class FakeImage {
  onload?: () => void;
  set src(_url: string) {
    finishLoading = () => this.onload?.();
  }
}

const store = () => useSceneStore.getState();
const getLayer = () => store().drawNodes.find((n) => n.id === "layer") as Node;

function removeBackground() {
  return store().finishRemoveBackground("layer", "mf_1", RESULT_URL);
}

beforeEach(() => {
  vi.stubGlobal("Image", FakeImage);
  const layer = new Node({
    id: "layer",
    type: "image",
    x: 10,
    y: 10,
    width: 100,
    height: 100,
    fill: "transparent",
    imageFile: photo,
  });
  useSceneStore.setState({ drawNodes: [layer], history: [], historyIndex: -1 });
  store().saveState();
});

afterEach(() => {
  vi.unstubAllGlobals();
});

it("replaces the image of a layer and keeps edits made while it loaded", async () => {
  const removal = removeBackground();
  store().updateNode("layer", { x: 300, rotation: 45 }, false);
  finishLoading();
  await removal;

  expect(getLayer()).toMatchObject({
    imageUrl: RESULT_URL,
    imageFile: undefined,
    imageElement: expect.any(FakeImage),
    x: 300,
    y: 10,
    rotation: 45,
  });
  expect(store().history.at(-1)?.drawNodes[0]).toMatchObject({
    imageUrl: RESULT_URL,
    x: 300,
  });
});

it.each([
  { imageFile: new File(["other"], "other.png", { type: "image/png" }) },
  { imageUrl: "https://cdn/other.png" },
])("leaves a layer alone that got another image meanwhile", async (image) => {
  const removal = removeBackground();
  store().updateNode("layer", image, false);
  const layer = getLayer();
  const { history } = store();
  finishLoading();
  await removal;

  expect(getLayer()).toBe(layer);
  expect(store().history).toBe(history);
});

it("does not bring back a layer that was deleted meanwhile", async () => {
  const removal = removeBackground();
  useSceneStore.setState({ drawNodes: [] });
  const { history } = store();
  finishLoading();
  await removal;

  expect(store().drawNodes).toEqual([]);
  expect(store().history).toBe(history);
});
