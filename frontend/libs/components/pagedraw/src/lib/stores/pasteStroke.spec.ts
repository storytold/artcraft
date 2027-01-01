import { Node } from "../Node";
import { LineNode, useSceneStore } from "./SceneState";

beforeEach(() => {
  useSceneStore.setState(useSceneStore.getInitialState(), true);
});

it.each([
  ["a new stroke", { x: 0, y: 0 }],
  ["a stroke that was moved", { x: 100, y: 50 }],
  ["a stroke that was scaled and turned", { x: 100, y: 50, scaleX: 3, scaleY: 3, rotation: 90 }],
])("pastes %s as far from the original as a shape", (_name, placed) => {
  const line: LineNode = {
    id: "line", type: "line", points: [0, 0, 40, 0], stroke: "#000", strokeWidth: 5, draggable: true, ...placed,
  };
  const shape = new Node({ id: "shape", type: "rectangle", x: 10, y: 10, width: 40, height: 40, fill: "red" });
  useSceneStore.setState({ drawNodes: [shape, line], selectedNodeIds: ["shape", "line"] });

  useSceneStore.getState().copySelectedItems();
  useSceneStore.getState().pasteItems();

  const [pastedShape, pastedLine] = useSceneStore.getState().drawNodes.slice(2) as [Node, LineNode];
  const from = firstPoint(line);
  const to = firstPoint(pastedLine);
  expect(to.x - from.x).toBeCloseTo(pastedShape.x - shape.x);
  expect(to.y - from.y).toBeCloseTo(pastedShape.y - shape.y);
});

/** Where the canvas draws the stroke's first point: scaled, turned, then moved. */
const firstPoint = ({ points, x = 0, y = 0, scaleX = 1, scaleY = 1, rotation = 0 }: LineNode) => {
  const [px, py] = [points[0] * scaleX, points[1] * scaleY];
  const angle = (rotation * Math.PI) / 180;
  return {
    x: x + px * Math.cos(angle) - py * Math.sin(angle),
    y: y + px * Math.sin(angle) + py * Math.cos(angle),
  };
};
