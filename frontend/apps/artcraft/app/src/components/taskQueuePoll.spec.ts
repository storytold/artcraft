import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { GetTaskQueue } from "@storyteller/tauri-api";
import { subscribeToTaskQueuePoll, type TaskQueueSnapshot } from "./taskQueuePoll";

vi.mock("@storyteller/tauri-api", () => ({ GetTaskQueue: vi.fn() }));

beforeEach(() => {
  vi.useFakeTimers();
  vi.mocked(GetTaskQueue).mockReset().mockResolvedValue({ tasks: [] });
});

afterEach(() => {
  vi.useRealTimers();
});

it("shares each poll between mounted views and stops after the last unsubscribe", async () => {
  const topBar = vi.fn();
  const feed = vi.fn();
  const stopTopBar = subscribeToTaskQueuePoll(topBar);
  await vi.advanceTimersByTimeAsync(1000);
  const stopFeed = subscribeToTaskQueuePoll(feed);
  try {
    await vi.advanceTimersByTimeAsync(5000);
    expect(GetTaskQueue).toHaveBeenCalledTimes(1);
    expect(topBar).toHaveBeenCalledTimes(1);
    expect(feed).toHaveBeenCalledWith(topBar.mock.calls[0][0]);
    stopTopBar();
    await vi.advanceTimersByTimeAsync(5000);
    expect(topBar).toHaveBeenCalledTimes(1);
    expect(feed).toHaveBeenCalledTimes(2);
  } finally {
    stopTopBar();
    stopFeed();
  }
  await vi.advanceTimersByTimeAsync(5000);
  expect(GetTaskQueue).toHaveBeenCalledTimes(2);
});

it("skips overlapping reads, ignores unmounted views and retries failed polls", async () => {
  let finish!: (snapshot: TaskQueueSnapshot) => void;
  vi.mocked(GetTaskQueue)
    .mockImplementationOnce(() => new Promise(resolve => { finish = resolve; }))
    .mockRejectedValueOnce(new Error("queue unavailable"));
  const first = vi.fn();
  const other = vi.fn();
  const stopFirst = subscribeToTaskQueuePoll(first);
  const stopOther = subscribeToTaskQueuePoll(other);
  try {
    await vi.advanceTimersByTimeAsync(10000);
    expect(GetTaskQueue).toHaveBeenCalledTimes(1);
    stopFirst();
    finish({ tasks: [] });
    await vi.advanceTimersByTimeAsync(10000);
    expect(first).not.toHaveBeenCalled();
    expect(other).toHaveBeenCalledTimes(2);
    expect(GetTaskQueue).toHaveBeenCalledTimes(3);
  } finally {
    stopFirst();
    stopOther();
  }
});

it("waits for the previous poll to settle when the last view remounts", async () => {
  let finish!: (snapshot: TaskQueueSnapshot) => void;
  vi.mocked(GetTaskQueue).mockImplementationOnce(
    () => new Promise(resolve => { finish = resolve; }),
  );
  const receive = vi.fn();
  const unsubscribe = subscribeToTaskQueuePoll(receive);
  await vi.advanceTimersByTimeAsync(5000);
  unsubscribe();

  const stopRemounted = subscribeToTaskQueuePoll(receive);
  try {
    await vi.advanceTimersByTimeAsync(5000);
    expect(GetTaskQueue).toHaveBeenCalledTimes(1);
    finish({ tasks: [] });
    await vi.advanceTimersByTimeAsync(0);
    expect(receive).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(5000);
    expect(GetTaskQueue).toHaveBeenCalledTimes(2);
    expect(receive).toHaveBeenCalledTimes(1);
  } finally {
    stopRemounted();
    finish({ tasks: [] });
  }
});
