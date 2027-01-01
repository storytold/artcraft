import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { VideoFrameExtractor } from "./VideoFrameExtractor";

vi.mock("@storyteller/api", () => ({ MediaUploadApi: vi.fn(), EIntermediateFile: {} }));
vi.mock("@storyteller/tauri-api", () => ({ downloadFileFromUrl: vi.fn() }));
vi.mock("@storyteller/ui-gallery-modal", () => ({ GalleryModal: () => null }));
vi.mock("@storyteller/ui-promptbox", () => ({ usePromptVideoStore: vi.fn() }));
vi.mock("~/pages/Stores/TabState", () => ({ useTabStore: vi.fn() }));
vi.mock("../../components/reusable/VideoTransportControls", () => ({ VideoTransportControls: () => null }));

beforeEach(() => {
  vi.stubGlobal(
    "URL",
    class extends URL {
      static override createObjectURL = () => "blob:video";
      static override revokeObjectURL = () => undefined;
    },
  );
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

it("starts extracting at the frame the video was paused on", () => {
  const { container } = render(<VideoFrameExtractor />);
  const video = openVideo(container);

  setPlayback(video, { paused: false, currentTime: 1.25 });
  fireEvent.timeUpdate(video);
  expect(screen.getByText("00:01.250")).toBeTruthy();

  // Browsers send "timeupdate" and then "pause" once the video has stopped.
  setPlayback(video, { paused: true, currentTime: 1.5 });
  fireEvent.timeUpdate(video);
  fireEvent.pause(video);

  expect(screen.getByText("00:01.500")).toBeTruthy();
});

function openVideo(container: HTMLElement): HTMLVideoElement {
  const input = container.querySelector('input[type="file"]') as HTMLInputElement;
  fireEvent.change(input, { target: { files: [new File(["x"], "clip.mp4", { type: "video/mp4" })] } });
  return container.querySelector("video") as HTMLVideoElement;
}

function setPlayback(video: HTMLVideoElement, state: { paused: boolean; currentTime: number }) {
  for (const [name, value] of Object.entries(state)) {
    Object.defineProperty(video, name, { value, writable: true, configurable: true });
  }
}
