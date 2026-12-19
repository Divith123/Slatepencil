import { API_URL } from "@/config";
import { isTransient, RETRIES, retryDelay } from "@/lib/http";

import { authClient } from "./auth-client";

const wait = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

/**
 * Calls the Rust API with the person's session cookie. Throws when there is no connection (the
 * sync engine reads that as offline); a restarting server is retried a few times with backoff, any
 * other answer, a refusal included, is returned as it is.
 */
export async function fetchJson(path: string, init: RequestInit = {}): Promise<Response> {
  const cookie = await authClient.getCookie();
  const headers = new Headers(init.headers);
  if (cookie) headers.set("cookie", cookie);
  if (init.body !== undefined && !headers.has("content-type"))
    headers.set("content-type", "application/json");
  headers.set("accept", "application/json");
  for (let attempt = 0; ; attempt += 1) {
    // `credentials: "omit"`: the cookie is sent by hand, from the OS key store, not by the platform jar.
    const response = await fetch(`${API_URL}${path}`, { ...init, headers, credentials: "omit" });
    if (!isTransient(response.status) || attempt >= RETRIES) return response;
    await wait(retryDelay(attempt));
  }
}
