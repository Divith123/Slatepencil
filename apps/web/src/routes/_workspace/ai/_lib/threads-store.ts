import { useSyncExternalStore } from "react";

import { createListeners } from "@/lib/browser/listeners";
import { deleteThreadOnServer, fetchThreads, renameThreadOnServer, type AiThread } from "./ai-api";

/**
 * The conversation list, shared by the sidebar and the chat screens. It is a module-level
 * store, so renaming or deleting in one place shows in the other without passing props.
 */
interface ThreadsState {
  threads: readonly AiThread[];
  loaded: boolean;
}

const EMPTY: ThreadsState = { threads: [], loaded: false };

let state: ThreadsState = EMPTY;
const { subscribe, emit } = createListeners();

function publish(next: ThreadsState) {
  state = next;
  emit();
}

export const useAiThreads = () =>
  useSyncExternalStore(
    subscribe,
    () => state,
    () => EMPTY,
  );

export async function refreshThreads(): Promise<void> {
  try {
    publish({ threads: await fetchThreads(), loaded: true });
  } catch {
    // Keep what is shown; the list is a convenience, not the conversation itself.
    publish({ ...state, loaded: true });
  }
}

export async function renameThread(id: string, title: string): Promise<void> {
  const trimmed = title.trim();
  const previous = state;
  publish({
    ...state,
    threads: state.threads.map((thread) =>
      thread.id === id ? { ...thread, title: trimmed } : thread,
    ),
  });
  try {
    await renameThreadOnServer(id, trimmed);
  } catch {
    publish(previous);
  }
}

export async function deleteThread(id: string): Promise<boolean> {
  try {
    await deleteThreadOnServer(id);
  } catch {
    return false;
  }
  publish({ ...state, threads: state.threads.filter((thread) => thread.id !== id) });
  return true;
}
