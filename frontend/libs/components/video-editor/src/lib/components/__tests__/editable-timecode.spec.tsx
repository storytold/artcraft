import { render, renderHook, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, expect, test, vi } from "vitest";

import { useKeybindingsListener } from "../../actions/use-keybindings";
import { EditorCore } from "../../core";
import { DEFAULT_FPS } from "../../fps/defaults";
import { mediaTimeFromSeconds, ZERO_MEDIA_TIME } from "../../wasm";
import { EditableTimecode } from "../editable-timecode";

afterEach(() => EditorCore.reset());

test.each(["Tab", "click"])(
  "applies a corrected timecode on %s after Enter rejected the first value",
  async (action) => {
    const { user, onTimeChange } = await correctRejectedTimecode();
    if (action === "Tab") {
      await user.tab();
      expect(document.activeElement).toBe(
        screen.getByRole("button", { name: "Next" }),
      );
    } else {
      await user.click(screen.getByText("00:00:10:00"));
    }

    expect(onTimeChange).toHaveBeenCalledTimes(1);
    expect(onTimeChange).toHaveBeenCalledWith({
      time: mediaTimeFromSeconds({ seconds: 3 }),
    });
    expect(screen.queryByRole("textbox")).toBeNull();
  },
);

test("Escape cancels a corrected timecode without seeking", async () => {
  const { user, onTimeChange } = await correctRejectedTimecode();
  await user.keyboard("{Escape}");
  expect(onTimeChange).not.toHaveBeenCalled();
  expect(screen.queryByRole("textbox")).toBeNull();
});

async function correctRejectedTimecode() {
  const user = userEvent.setup();
  const onTimeChange = vi.fn();
  renderHook(useKeybindingsListener);
  render(
    <>
      <EditableTimecode
        time={ZERO_MEDIA_TIME}
        duration={mediaTimeFromSeconds({ seconds: 10 })}
        fps={DEFAULT_FPS}
        onTimeChange={onTimeChange}
      />
      <span>00:00:10:00</span>
      <button>Next</button>
    </>,
  );

  await user.click(screen.getByRole("button", { name: "00:00:00:00" }));
  const input = screen.getByRole("textbox");
  await user.clear(input);
  await user.keyboard("oops{Enter}");
  expect(onTimeChange).not.toHaveBeenCalled();
  expect(document.activeElement).toBe(input);

  await user.clear(input);
  await user.keyboard("00:00:03:00");
  return { user, onTimeChange };
}
