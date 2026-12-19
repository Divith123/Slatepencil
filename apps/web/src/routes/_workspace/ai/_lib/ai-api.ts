import { callApi, readFailure } from "@/lib/api/client";

export interface AiThread {
  id: string;
  title: string;
  updatedAt: string;
}

export interface AiMessage {
  id: string;
  role: "user" | "assistant";
  content: string;
}

const FALLBACK_MESSAGE = "Something went wrong. Try again.";

const request = (path: string, init?: RequestInit) => callApi(`/v1/ai${path}`, init);

const failure = (response: Response) => readFailure(response, FALLBACK_MESSAGE);

export async function fetchStatus(): Promise<{ configured: boolean }> {
  const response = await request("/status");
  if (!response.ok) throw await failure(response);
  return (await response.json()) as { configured: boolean };
}

export async function fetchThreads(): Promise<AiThread[]> {
  const response = await request("/threads");
  if (!response.ok) throw await failure(response);
  return ((await response.json()) as { threads: AiThread[] }).threads;
}

export async function createThread(): Promise<string> {
  const response = await request("/threads", { method: "POST" });
  if (!response.ok) throw await failure(response);
  return ((await response.json()) as { id: string }).id;
}

export async function fetchThread(
  id: string,
): Promise<{ thread: AiThread; messages: AiMessage[] } | null> {
  const response = await request(`/threads/${id}`);
  if (response.status === 404) return null;
  if (!response.ok) throw await failure(response);
  return (await response.json()) as { thread: AiThread; messages: AiMessage[] };
}

export async function renameThreadOnServer(id: string, title: string): Promise<void> {
  const response = await request(`/threads/${id}`, {
    method: "PATCH",
    body: JSON.stringify({ title }),
  });
  if (!response.ok) throw await failure(response);
}

export async function deleteThreadOnServer(id: string): Promise<void> {
  const response = await request(`/threads/${id}`, { method: "DELETE" });
  if (!response.ok) throw await failure(response);
}

/** Sends a message and reports the reply as it grows, as the whole text so far. */
export async function streamMessage(
  threadId: string,
  content: string,
  options: { signal: AbortSignal; onText: (text: string) => void },
): Promise<void> {
  const response = await request(`/threads/${threadId}/messages`, {
    method: "POST",
    signal: options.signal,
    body: JSON.stringify({ content }),
  });
  if (!response.ok || response.body === null) throw await failure(response);

  let text = "";
  await response.body.pipeThrough(new TextDecoderStream()).pipeTo(
    new WritableStream<string>({
      write(chunk) {
        text += chunk;
        options.onText(text);
      },
    }),
  );
}
