import * as THREE from "three";
import type { PageSceneAdapter } from "../adapter";
import { addKeyframe } from "../actions/timeline";
import Editor from "./editor";

// Scene imports Spark for splat loading; none of these tests load one.
vi.mock("@sparkjsdev/spark", async () => {
  const { Object3D } = await import("three");
  return {
    SplatMesh: class extends Object3D {},
    SparkRenderer: class extends Object3D {},
  };
});

// The Addons barrel pulls in a lottie canvas module jsdom cannot run.
vi.mock("three/examples/jsm/Addons.js", async () => {
  const { Mesh } = await import("three");
  return { MMDAnimationHelper: class {}, Water: class extends Mesh {} };
});

// The Stats panel draws on a 2D canvas, which jsdom does not have.
vi.mock("three/examples/jsm/libs/stats.module", () => ({
  default: class {},
}));

// The loading labels fetch a font by a relative URL.
vi.mock("./placeholder_manager", () => ({
  LoadingPlaceHolderManager: class {
    initialize() {}
  },
}));

describe("undo after the scene is replaced", () => {
  it.each([
    ["New scene", (editor: Editor) => editor.newScene("")],
    ["Load my scene", (editor: Editor) => editor.loadScene("m_other")],
  ])("%s leaves nothing of the old scene to undo", async (_, replaceScene) => {
    const editor = makeEditor();
    const cube = new THREE.Mesh();
    editor.activeScene.scene.add(cube);
    addKeyframe(editor, cube.uuid, 0);
    addKeyframe(editor, cube.uuid, 1);

    await replaceScene(editor);
    await editor.history.undo();

    expect(editor.timelineController.getTimeline()!.tracks).toEqual([]);
    expect(editor.history.canUndo()).toBe(false);
  });
});

function makeEditor(): Editor {
  return new Editor({
    loadScene: async () => ({ version: 2, scene: [], skybox: "m_1" }),
  } as unknown as PageSceneAdapter);
}
