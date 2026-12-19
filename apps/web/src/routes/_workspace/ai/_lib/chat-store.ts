import { useSyncExternalStore } from "react";

import { createListeners } from "@/lib/browser/listeners";
import { createThread, fetchThread, streamMessage, type AiMessage } from "./ai-api";
import { refreshThreads } from "./threads-store";

/**
 * Each conversation's messages and in-flight reply live here rather than in a component, so a
 * reply keeps writing while the screen changes: sending the first message moves a new chat to
 * its own address, and that must not interrupt the answer.
 */
export interface ChatSession {
  messages: readonly AiMessage[];
  /** The reply as written so far, empty when none is in progress. */
  reply: string;
  phase: "idle" | "waiting" | "streaming";
  error: string | null;
  loaded: boolean;
  missing: boolean;
}

const BLANK: ChatSession = {
  messages: [],
  reply: "",
  phase: "idle",
  error: null,
  loaded: false,
  missing: false,
};

const sessions = new Map<string, ChatSession>();
const controllers = new Map<string, AbortController>();
const { subscribe, emit } = createListeners();

function update(id: string, patch: Partial<ChatSession>) {
  sessions.set(id, { ...(sessions.get(id) ?? BLANK), ...patch });
  emit();
}

export const useChatSession = (id: string | undefined): ChatSession =>
  useSyncExternalStore(
    subscribe,
    () => (id === undefined ? BLANK : (sessions.get(id) ?? BLANK)),
    () => BLANK,
  );

/** Loads a conversation's messages once, unless it is already on screen or being written. */
export async function loadChat(id: string): Promise<void> {
  const session = sessions.get(id);
  if (session?.loaded) return;
  try {
    const found = await fetchThread(id);
    if (found === null) {
      update(id, { loaded: true, missing: true });
      return;
    }
    update(id, { loaded: true, messages: found.messages });
  } catch (error) {
    update(id, {
      loaded: true,
      error: error instanceof Error ? error.message : "Something went wrong. Try again.",
    });
  }
}

/**
 * Sends a message. A new chat is created first; `onCreated` runs with its id before the reply
 * starts, so the screen can move to the chat's own address.
 */
export async function sendMessage(
  threadId: string | undefined,
  content: string,
  onCreated: (id: string) => void,
): Promise<void> {
  let id = threadId;
  if (id === undefined) {
    try {
      id = await createThread();
    } catch (error) {
      throw error instanceof Error ? error : new Error("Something went wrong. Try again.");
    }
    update(id, { loaded: true });
    onCreated(id);
  }

  const chatId = id;
  const current = sessions.get(chatId) ?? BLANK;
  update(chatId, {
    messages: [...current.messages, { id: crypto.randomUUID(), role: "user", content }],
    reply: "",
    phase: "waiting",
    error: null,
  });

  const controller = new AbortController();
  controllers.set(chatId, controller);
  let written = "";
  let failure: string | null = null;

  try {
    await streamMessage(chatId, content, {
      signal: controller.signal,
      onText: (text) => {
        written = text;
        update(chatId, { reply: text, phase: "streaming" });
      },
    });
  } catch (error) {
    // Stopping the reply aborts the request on purpose; it is not a failure to report.
    if (!(error instanceof DOMException && error.name === "AbortError")) {
      failure = error instanceof Error ? error.message : "Something went wrong. Try again.";
    }
  } finally {
    controllers.delete(chatId);
  }

  const settled = sessions.get(chatId) ?? BLANK;
  update(chatId, {
    messages:
      written.trim() === ""
        ? settled.messages
        : [...settled.messages, { id: crypto.randomUUID(), role: "assistant", content: written }],
    reply: "",
    phase: "idle",
    error: failure,
  });
  void refreshThreads();
}

export function stopReply(id: string): void {
  controllers.get(id)?.abort();
}
