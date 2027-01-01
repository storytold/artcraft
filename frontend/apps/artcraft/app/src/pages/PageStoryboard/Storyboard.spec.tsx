import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { Storyboard } from "./Storyboard";
import { useStoryboardStore } from "./StoryboardStore";

type Point = [number, number];

/** Start and end of every line the sketch canvas strokes. */
let strokes: { from: Point; to: Point }[];

beforeEach(() => {
  strokes = [];
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(
    recordingContext() as unknown as RenderingContext,
  );
  vi.spyOn(HTMLCanvasElement.prototype, "toDataURL").mockReturnValue("data:image/png;base64,");
  // The size of the canvas itself, so pointer and canvas coordinates match.
  vi.spyOn(HTMLCanvasElement.prototype, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 0, 1280, 720));
  Object.assign(HTMLCanvasElement.prototype, {
    setPointerCapture: () => undefined,
    releasePointerCapture: () => undefined,
  });
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  useStoryboardStore.getState().reset();
});

it("sketches a fast stroke without gaps, up to where the pointer stopped", () => {
  useStoryboardStore.getState().addBoard();
  const { container } = render(<Storyboard />);
  fireEvent.click(screen.getByText("Sketch"));
  const canvas = container.querySelector("canvas") as HTMLCanvasElement;

  const path: Point[] = [[100, 100], [200, 100], [300, 180], [300, 300]];
  fireEvent(canvas, pointer("pointerdown", path[0]));
  for (const point of path.slice(1)) fireEvent(canvas, pointer("pointermove", point));
  fireEvent(canvas, pointer("pointerup", path[path.length - 1]));

  expect(strokes[0].from).toEqual(path[0]);
  strokes.slice(1).forEach((stroke, i) => expect(stroke.from).toEqual(strokes[i].to));
  expect(strokes[strokes.length - 1].to).toEqual(path[path.length - 1]);
});

function pointer(type: string, [clientX, clientY]: Point) {
  return new MouseEvent(type, { bubbles: true, clientX, clientY });
}

function recordingContext() {
  let from: Point = [0, 0];
  let to: Point = [0, 0];
  return {
    fillRect: () => undefined,
    getImageData: () => ({}),
    beginPath: () => undefined,
    arc: () => undefined,
    fill: () => undefined,
    moveTo: (x: number, y: number) => {
      from = [x, y];
    },
    lineTo: (x: number, y: number) => {
      to = [x, y];
    },
    quadraticCurveTo: (_cx: number, _cy: number, x: number, y: number) => {
      to = [x, y];
    },
    stroke: () => strokes.push({ from, to }),
  };
}
