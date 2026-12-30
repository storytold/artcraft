import * as THREE from "three";
import type Editor from "./editor";
import Scene from "./scene";
import { SceneManager } from "./scene_manager_api";
import { addShape } from "../actions/addShape";
import { demoShapeItems } from "../signals/demoAssets";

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

describe("copy and paste", () => {
  // Water needs a WebGL reflection target, so it is left out.
  const shapes = demoShapeItems.filter((item) => item.media_id !== "Water");

  it.each(shapes)("pastes a visible copy of the $name shape", async (item) => {
    const { editor, sceneManager, scene } = makeEditor();
    const uuid = await addShape(editor, item);
    const original = scene.get_object_by_uuid(uuid!) as THREE.Mesh;
    sceneManager.select_object(original.uuid);

    await sceneManager.copy();
    const first = (await sceneManager.paste()) as THREE.Mesh;
    // paste() re-copies what it pasted, so this duplicates the duplicate.
    const second = (await sceneManager.paste()) as THREE.Mesh;

    for (const pasted of [first, second]) {
      expect(pasted.geometry.type).toBe(original.geometry.type);
      expect(pasted.name).toBe(original.name);
      // Undo, redo and scene loading rebuild the shape from this key.
      expect(pasted.userData.shapeKey).toBe(item.media_id);
    }
  });
});

function makeEditor() {
  const scene = new Scene("test", "::CAM::", () => undefined, 1, {
    getCameras: () => [],
    getSelectedCameraId: () => "main",
    fetchAsset: () => Promise.reject(new Error("no network in tests")),
    getMediaUrlByToken: () => Promise.reject(new Error("no network in tests")),
  });
  const mouseControls = {
    selected: [] as THREE.Object3D[],
    selectObject(object: THREE.Object3D) {
      this.selected = [object];
    },
  };
  const bus = { emit: vi.fn() };
  const sceneManager = new SceneManager(
    1,
    mouseControls as never,
    scene,
    bus as never,
  );
  const editor = {
    activeScene: scene,
    sceneManager,
    bus,
    entranceAnimator: { play: vi.fn() },
    history: { record: vi.fn() },
    selection: { refreshOutliner: vi.fn() },
  } as unknown as Editor;
  return { editor, sceneManager, scene };
}
