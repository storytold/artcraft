import { Node } from "../Node";
import { useSceneStore } from "./SceneState";

const initialScene = useSceneStore.getInitialState();

describe("undo and redo while images load", () => {
  let finishLoads: (() => void)[];

  beforeEach(() => {
    finishLoads = [];
    useSceneStore.setState(initialScene, true);
    vi.spyOn(Node.prototype, "setImageFromUrl").mockImplementation(
      () => new Promise((resolve) => finishLoads.push(resolve)),
    );
    // Four steps: an image alone, then one more rectangle each time.
    const nodes = [image("image"), rectangle("a"), rectangle("b"), rectangle("c")];
    nodes.forEach((_, i) => {
      useSceneStore.setState({ drawNodes: nodes.slice(0, i + 1) });
      useSceneStore.getState().saveState();
    });
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it("goes back one step for each undo", async () => {
    const undos = [useSceneStore.getState().undo(), useSceneStore.getState().undo()];
    finishLoads.forEach((finish) => finish());
    await Promise.all(undos);

    expect(shownIds()).toEqual(["image", "a"]);
  });

  it("shows the last request when an earlier one finishes loading after it", async () => {
    const undo = useSceneStore.getState().undo();
    const redo = useSceneStore.getState().redo();
    finishLoads[1]();
    await redo;
    finishLoads[0]();
    await undo;

    expect(shownIds()).toEqual(["image", "a", "b", "c"]);
  });

  it("still undoes the step before after a scene is imported while images load", async () => {
    const scene = await useSceneStore.getState().exportSceneAsJson();
    const undo = useSceneStore.getState().undo();
    useSceneStore.getState().importSceneFromJson(scene);
    finishLoads.forEach((finish) => finish());
    await undo;
    expect(shownIds()).toEqual(["image", "a", "b"]);

    finishLoads = [];
    const next = useSceneStore.getState().undo();
    finishLoads.forEach((finish) => finish());
    await next;
    expect(shownIds()).toEqual(["image", "a"]);
  });

  it("stays empty after undoing everything", async () => {
    const undos = [0, 1, 2, 3].map(() => useSceneStore.getState().undo());
    finishLoads.forEach((finish) => finish());
    await Promise.all(undos);
    expect(shownIds()).toEqual([]);

    // The next edit is recorded again.
    useSceneStore.getState().addNode(rectangle("new"));
    expect(useSceneStore.getState().history).toHaveLength(1);
  });
});

const shownIds = () => useSceneStore.getState().drawNodes.map((n) => n.id);

const rectangle = (id: string) =>
  new Node({ id, type: "rectangle", x: 0, y: 0, width: 10, height: 10, fill: "red" });

const image = (id: string) =>
  new Node({ id, type: "image", x: 0, y: 0, width: 10, height: 10, fill: "transparent", imageUrl: "https://example.test/a.png" });
