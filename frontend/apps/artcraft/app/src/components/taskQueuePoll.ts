import { GetTaskQueue } from "@storyteller/tauri-api";

export type TaskQueueSnapshot = Awaited<ReturnType<typeof GetTaskQueue>>;
type Listener = (snapshot: TaskQueueSnapshot) => void;

const listeners = new Set<Listener>();
let timer: number | undefined;

export function subscribeToTaskQueuePoll(receive: Listener) {
  // Keep each subscription distinct across component unmounts and remounts.
  const listener: Listener = snapshot => receive(snapshot);
  listeners.add(listener);

  if (timer === undefined) {
    let pending = false;
    const poll = async () => {
      if (pending) return;
      pending = true;
      const subscribed = [...listeners];
      try {
        const snapshot = await GetTaskQueue();
        for (const notify of subscribed) {
          if (listeners.has(notify)) notify(snapshot);
        }
      } catch {
        // The next poll retries the queue read.
      } finally {
        pending = false;
      }
    };
    timer = window.setInterval(() => void poll(), 5000);
  }

  return () => {
    listeners.delete(listener);
    if (listeners.size === 0) {
      window.clearInterval(timer);
      timer = undefined;
    }
  };
}
