import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { Storyboard } from "./Storyboard";
import { useStoryboardStore } from "./StoryboardStore";

const ctx = {
  fillRect: vi.fn(),
  getImageData: vi.fn(() => ({})),
  beginPath: vi.fn(),
  arc: vi.fn(),
  fill: vi.fn(),
  fillStyle: "",
  strokeStyle: "",
  globalCompositeOperation: "source-over",
};

beforeEach(() => {
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(ctx as unknown as RenderingContext);
  Object.assign(HTMLCanvasElement.prototype, { setPointerCapture: () => undefined });
});

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
  useStoryboardStore.getState().reset();
});

it("erases to the sketch's background instead of cutting holes in it", () => {
  useStoryboardStore.getState().addBoard();
  const { container } = render(<Storyboard />);
  fireEvent.click(screen.getByText("Sketch"));
  const background = ctx.fillStyle;

  const canvas = container.querySelector("canvas") as HTMLCanvasElement;
  fireEvent(canvas, new MouseEvent("pointerdown", { bubbles: true }));
  expect(ctx.fillStyle).not.toBe(background);

  fireEvent.click(screen.getByTitle("Eraser"));
  fireEvent(canvas, new MouseEvent("pointerdown", { bubbles: true }));
  expect(ctx.globalCompositeOperation).toBe("source-over");
  expect(ctx.fillStyle).toBe(background);
  expect(ctx.strokeStyle).toBe(background);
});
