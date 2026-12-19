import { readFileSync } from "node:fs";
import { describe, expect, it, vi } from "vitest";

type Listener = (event: unknown) => void;

/** Runs public/sw.js against a stand-in for the worker's globals and returns what it registered. */
function load(network: (url: string) => { status: number; type: string }) {
  const listeners = new Map<string, Listener>();
  const store = new Map<string, unknown>();
  const cache = {
    match: async (request: { url: string }) => store.get(request.url),
    put: async (request: { url: string }, response: unknown) =>
      void store.set(request.url, response),
    keys: async () => [...store.keys()].map((url) => ({ url })),
    delete: async (request: { url: string }) => store.delete(request.url),
  };
  const fetched: string[] = [];
  const self = {
    location: { origin: "https://app.test" },
    addEventListener: (type: string, listener: Listener) => void listeners.set(type, listener),
    skipWaiting: vi.fn(),
    clients: { claim: vi.fn() },
  };
  const caches = {
    open: async () => cache,
    keys: async () => ["old-cache", "slatepencil-assets-v1"],
    delete: vi.fn(async () => true),
  };
  const fetchFn = async (request: { url: string }) => {
    fetched.push(request.url);
    const answer = network(request.url);
    return { ...answer, clone: () => ({ ...answer }) };
  };
  new Function("self", "caches", "fetch", readFileSync("public/sw.js", "utf8"))(
    self,
    caches,
    fetchFn,
  );
  const fetchEvent = (url: string, method = "GET") => {
    const answered: Promise<unknown>[] = [];
    listeners.get("fetch")?.({
      request: { url, method },
      respondWith: (p: Promise<unknown>) => answered.push(p),
    });
    return answered;
  };
  return { self, caches, store, fetched, fetchEvent, listeners };
}

const ok = () => ({ status: 200, type: "basic" });

describe("the assets cache worker", () => {
  it("activates at once and removes the caches of older versions", async () => {
    const { self, caches, listeners } = load(ok);
    listeners.get("install")?.({});
    expect(self.skipWaiting).toHaveBeenCalled();
    const waits: Promise<unknown>[] = [];
    listeners.get("activate")?.({ waitUntil: (p: Promise<unknown>) => waits.push(p) });
    await Promise.all(waits);
    expect(caches.delete).toHaveBeenCalledWith("old-cache");
    expect(caches.delete).not.toHaveBeenCalledWith("slatepencil-assets-v1");
  });

  it("fetches a hashed file once, then serves it from the cache", async () => {
    const { fetched, fetchEvent } = load(ok);
    await Promise.all(fetchEvent("https://app.test/assets/index-ABC.js"));
    await Promise.all(fetchEvent("https://app.test/assets/index-ABC.js"));
    expect(fetched).toEqual(["https://app.test/assets/index-ABC.js"]);
  });

  it("leaves pages, API calls, writes and other origins to the network", () => {
    const { fetchEvent } = load(ok);
    for (const [url, method] of [
      ["https://app.test/", "GET"],
      ["https://app.test/v1/students", "GET"],
      ["https://app.test/api/auth/get-session", "GET"],
      ["https://app.test/assets/index-ABC.js", "POST"],
      ["https://other.test/assets/index-ABC.js", "GET"],
    ] as const) {
      expect(fetchEvent(url, method)).toHaveLength(0);
    }
  });

  it("does not keep an answer that is not a plain success", async () => {
    const { store, fetchEvent } = load(() => ({ status: 404, type: "basic" }));
    await Promise.all(fetchEvent("https://app.test/assets/gone.js"));
    expect(store.size).toBe(0);
  });
});
