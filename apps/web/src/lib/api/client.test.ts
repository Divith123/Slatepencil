import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { callApi, getFromApi, queryText, readFailure, setShownWorkspace } from "./client";

const json = (status: number, body: unknown = {}): Response =>
  new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });

const read = (payload: unknown): string => (payload as { name: string }).name;

describe("getFromApi", () => {
  const fetchMock = vi.fn<typeof fetch>();

  beforeEach(() => {
    vi.useFakeTimers();
    vi.stubGlobal("fetch", fetchMock);
    fetchMock.mockReset();
  });

  afterEach(() => {
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it("returns the parsed answer on success after one request", async () => {
    fetchMock.mockResolvedValueOnce(json(200, { name: "Asha" }));
    await expect(getFromApi("/x", read, "none")).resolves.toBe("Asha");
    expect(fetchMock).toHaveBeenCalledTimes(1);
  });

  it("passes back the signed-out value on 401 without retrying", async () => {
    fetchMock.mockResolvedValueOnce(json(401));
    await expect(getFromApi("/x", read, "none")).resolves.toBe("none");
    expect(fetchMock).toHaveBeenCalledTimes(1);
  });

  it.each([400, 403, 404, 409])(
    "answers undefined at once on %i instead of waiting through retries",
    async (status) => {
      fetchMock.mockResolvedValue(json(status));
      await expect(getFromApi("/x", read, "none")).resolves.toBeUndefined();
      expect(fetchMock).toHaveBeenCalledTimes(1);
    },
  );

  it.each([502, 503, 504])("retries %i, which a restarting API gives", async (status) => {
    fetchMock.mockResolvedValueOnce(json(status)).mockResolvedValueOnce(json(200, { name: "Ben" }));
    const result = getFromApi("/x", read, "none");
    await vi.advanceTimersByTimeAsync(250);
    await expect(result).resolves.toBe("Ben");
    expect(fetchMock).toHaveBeenCalledTimes(2);
  });

  it.each(["connection", 502, 503, 504])(
    "throws after six failed attempts for %s",
    async (failure) => {
      if (failure === "connection") fetchMock.mockRejectedValue(new TypeError("fetch failed"));
      else fetchMock.mockImplementation(async () => json(Number(failure)));
      const result = expect(getFromApi("/x", read, "none")).rejects.toThrow(
        "API unavailable after retries",
      );
      await vi.advanceTimersByTimeAsync(250 + 500 + 1000 + 2000 + 4000);
      await result;
      expect(fetchMock).toHaveBeenCalledTimes(6);
    },
  );

  it("throws on 500 instead of returning missing access", async () => {
    fetchMock.mockResolvedValueOnce(json(500));
    await expect(getFromApi("/v1/workspace/access", read, null)).rejects.toThrow(
      "API request failed (500)",
    );
    expect(fetchMock).toHaveBeenCalledTimes(1);
  });

  it("propagates an invalid response instead of returning missing access", async () => {
    fetchMock.mockResolvedValueOnce(new Response("not JSON", { status: 200 }));
    await expect(getFromApi("/v1/workspace/access", read, null)).rejects.toThrow();
    expect(fetchMock).toHaveBeenCalledTimes(1);
  });

  it("recovers from a restarting connection without returning the signed-out value", async () => {
    fetchMock
      .mockRejectedValueOnce(new TypeError("fetch failed"))
      .mockResolvedValueOnce(json(200, { name: "Ben" }));
    const result = getFromApi("/x", read, null);
    await vi.advanceTimersByTimeAsync(250);
    await expect(result).resolves.toBe("Ben");
  });

  it.each(["connection", 503])("waits for a multi-second API restart (%s)", async (failure) => {
    const started = Date.now();
    fetchMock.mockImplementation(async () => {
      if (Date.now() - started < 5000) {
        if (failure === "connection") throw new TypeError("fetch failed");
        return json(503);
      }
      return json(200, { name: "Ben" });
    });
    const result = getFromApi("/api/auth/get-session", read, null);
    await vi.advanceTimersByTimeAsync(7750);
    await expect(result).resolves.toBe("Ben");
    expect(fetchMock).toHaveBeenCalledTimes(6);
  });

  it("stops retrying if the restarted API confirms the session is signed out", async () => {
    fetchMock.mockRejectedValueOnce(new TypeError("fetch failed")).mockResolvedValueOnce(json(401));
    const result = getFromApi("/api/auth/get-session", read, null);
    await vi.advanceTimersByTimeAsync(250);
    await expect(result).resolves.toBeNull();
    expect(fetchMock).toHaveBeenCalledTimes(2);
  });

  it("sends the session cookie and never caches", async () => {
    fetchMock.mockResolvedValueOnce(json(200, { name: "Cy" }));
    await getFromApi("/v1/me", read, "none");
    const [, init] = fetchMock.mock.calls[0] ?? [];
    expect(init).toMatchObject({ credentials: "include", cache: "no-store" });
  });
});

describe("callApi", () => {
  const fetchMock = vi.fn<typeof fetch>();

  beforeEach(() => {
    vi.stubGlobal("fetch", fetchMock);
    fetchMock.mockReset();
    setShownWorkspace(null);
  });

  afterEach(() => {
    vi.unstubAllGlobals();
  });

  it("makes one request for the same read asked twice at once, and both can read it", async () => {
    fetchMock.mockImplementation(async () => json(200, { name: "Asha" }));
    const [first, second] = await Promise.all([callApi("/list"), callApi("/list")]);
    expect(fetchMock).toHaveBeenCalledTimes(1);
    expect(await first.json()).toEqual({ name: "Asha" });
    expect(await second.json()).toEqual({ name: "Asha" });
  });

  it("asks again once the first answer is in, and for a different address or institution", async () => {
    fetchMock.mockImplementation(async () => json(200, {}));
    await callApi("/list");
    await callApi("/list");
    expect(fetchMock).toHaveBeenCalledTimes(2);
    await Promise.all([callApi("/a"), callApi("/b")]);
    expect(fetchMock).toHaveBeenCalledTimes(4);
    setShownWorkspace("w1");
    const withWorkspace = callApi("/c");
    setShownWorkspace("w2");
    await Promise.all([withWorkspace, callApi("/c")]);
    expect(fetchMock).toHaveBeenCalledTimes(6);
  });

  it("never shares a write, or a read that carries options", async () => {
    fetchMock.mockImplementation(async () => json(200, {}));
    await Promise.all([
      callApi("/x", { method: "POST", body: "{}" }),
      callApi("/x", { method: "POST", body: "{}" }),
      callApi("/y", { signal: new AbortController().signal }),
      callApi("/y", { signal: new AbortController().signal }),
    ]);
    expect(fetchMock).toHaveBeenCalledTimes(4);
  });

  it("lets a failed read be asked again", async () => {
    fetchMock.mockRejectedValueOnce(new TypeError("fetch failed")).mockResolvedValueOnce(json(200));
    await expect(callApi("/z")).rejects.toThrow("fetch failed");
    await expect(callApi("/z")).resolves.toBeInstanceOf(Response);
  });
});

describe("readFailure", () => {
  it("says the API's sentence as it was written", async () => {
    const error = await readFailure(json(409, { message: "That is done." }), "Fallback.");
    expect(error.message).toBe("That is done.");
  });

  it("reads a list of things to put right as one message", async () => {
    const error = await readFailure(
      json(400, { message: ["Write the question.", "Mark exactly one choice as correct."] }),
      "Fallback.",
    );
    expect(error.message).toBe("Write the question. Mark exactly one choice as correct.");
  });

  it("falls back when the body says nothing usable", async () => {
    expect((await readFailure(json(500, { message: [] }), "Fallback.")).message).toBe("Fallback.");
    expect((await readFailure(json(500, { message: 4 }), "Fallback.")).message).toBe("Fallback.");
    expect((await readFailure(new Response("down", { status: 502 }), "Fallback.")).message).toBe(
      "Fallback.",
    );
  });
});

describe("queryText", () => {
  it("writes the fields that are set, and leaves the rest out", () => {
    expect(queryText({ q: "ash", limit: 20, offset: 0, day: undefined, kind: "" })).toBe(
      "?q=ash&limit=20&offset=0",
    );
  });

  it("writes nothing when nothing is set", () => {
    expect(queryText({})).toBe("");
    expect(queryText({ q: "", day: undefined })).toBe("");
  });

  it("escapes what would break the address", () => {
    expect(queryText({ q: "a&b c" })).toBe("?q=a%26b+c");
  });
});
