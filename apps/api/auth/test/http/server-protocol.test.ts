import { createServer } from "node:net";
import { afterEach, describe, expect, it } from "vitest";
import type { App } from "../../src/app.js";
import { createLogger } from "../../src/log.js";
import { startServer, type RunningServer } from "../../src/server.js";

const ONE_MIB = 1024 * 1024;

interface Seen {
  method: string;
  url: string;
  peer: string | null;
  contentType: string | null;
  body: string;
}

const lines: string[] = [];
const logger = createLogger({ json: true, write: (line) => lines.push(line) });
const running: RunningServer[] = [];

async function serving(handle: App["handle"]): Promise<{ server: RunningServer; base: string }> {
  const server = await startServer({ handle }, { port: 0, host: "127.0.0.1" }, logger);
  running.push(server);
  return { server, base: `http://127.0.0.1:${server.port}` };
}

afterEach(async () => {
  lines.length = 0;
  await Promise.allSettled(running.splice(0).map((server) => server.stop()));
});

describe("the HTTP server without a database behind it", () => {
  it("hands the handler the request as it was sent, and the socket's own address", async () => {
    const seen: Seen[] = [];
    const { base } = await serving(async (request, peer) => {
      seen.push({
        method: request.method,
        url: request.url,
        peer,
        contentType: request.headers.get("content-type"),
        body: await request.text(),
      });
      return Response.json({ ok: true });
    });

    const response = await fetch(`${base}/api/auth/sign-in/email?next=%2F`, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ email: "a@example.test" }),
    });

    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({ ok: true });
    expect(seen).toEqual([
      {
        method: "POST",
        url: `${base}/api/auth/sign-in/email?next=%2F`,
        peer: "127.0.0.1",
        contentType: "application/json",
        body: JSON.stringify({ email: "a@example.test" }),
      },
    ]);
  });

  it("sends every Set-Cookie line as a line of its own", async () => {
    const { base } = await serving(async () => {
      const headers = new Headers({ "content-type": "text/plain" });
      headers.append("set-cookie", "a=1; Path=/; HttpOnly");
      headers.append("set-cookie", "b=2; Path=/; Secure");
      return new Response("hi", { status: 201, headers });
    });

    const response = await fetch(`${base}/`);

    expect(response.status).toBe(201);
    expect(response.headers.getSetCookie()).toEqual([
      "a=1; Path=/; HttpOnly",
      "b=2; Path=/; Secure",
    ]);
  });

  it("accepts a body of exactly 1 MiB and refuses one byte more with 413", async () => {
    const lengths: number[] = [];
    const { base } = await serving(async (request) => {
      lengths.push((await request.arrayBuffer()).byteLength);
      return new Response(null, { status: 204 });
    });
    const post = (size: number) => fetch(`${base}/`, { method: "POST", body: "x".repeat(size) });

    expect((await post(ONE_MIB)).status).toBe(204);
    const refused = await post(ONE_MIB + 1);
    expect(refused.status).toBe(413);
    expect(await refused.json()).toMatchObject({ statusCode: 413 });
    expect(lengths).toEqual([ONE_MIB]);
  });

  it("refuses a body over 1 MiB that is streamed without a declared length", async () => {
    const { base } = await serving(async () => new Response(null, { status: 204 }));
    const chunk = new Uint8Array(ONE_MIB / 2).fill(120);
    const send = async (parts: number) => {
      let sent = 0;
      const stream = new ReadableStream<Uint8Array>({
        pull(controller) {
          if (sent === parts) controller.close();
          else {
            sent += 1;
            controller.enqueue(chunk);
          }
        },
      });
      return fetch(`${base}/`, { method: "POST", body: stream, duplex: "half" } as RequestInit);
    };

    expect((await send(2)).status).toBe(204);
    expect((await send(3)).status).toBe(413);
  });

  it("answers 500 without the error's details when the handler fails, and logs the failure", async () => {
    const { base } = await serving(async () => {
      throw new Error("secret detail that must not reach the client");
    });

    const response = await fetch(`${base}/`);
    const text = await response.text();

    expect(response.status).toBe(500);
    expect(JSON.parse(text)).toEqual({
      statusCode: 500,
      error: "Internal Server Error",
      message: "Something went wrong. Try again in a moment.",
    });
    expect(text).not.toContain("secret detail");
    expect(lines.join("\n")).toContain("request failed");
  });

  it("stops while a connection sits idle, and takes no connection afterwards", async () => {
    const { server, base } = await serving(async () => new Response("ok"));
    expect((await fetch(`${base}/`)).status).toBe(200);

    await server.stop();

    await expect(fetch(`${base}/`)).rejects.toThrow();
  });

  it("lets a request in flight finish before it stops", async () => {
    const signal = new EventTarget();
    const heard = (name: string) =>
      new Promise((resolve) => signal.addEventListener(name, resolve, { once: true }));
    const { server, base } = await serving(async () => {
      signal.dispatchEvent(new Event("arrived"));
      await heard("open");
      return new Response("late");
    });

    const arrived = heard("arrived");
    const pending = fetch(`${base}/`);
    await arrived;
    const stopped = server.stop();
    signal.dispatchEvent(new Event("open"));

    const response = await pending;
    expect(await response.text()).toBe("late");
    expect(response.headers.get("connection")).toBe("close");
    await stopped;
  });

  it("rejects when the port is taken", async () => {
    const taken = createServer();
    await new Promise<void>((resolve) => taken.listen(0, "127.0.0.1", resolve));
    const address = taken.address();
    const port = typeof address === "object" && address ? address.port : 0;
    try {
      await expect(
        startServer({ handle: async () => new Response("x") }, { port, host: "127.0.0.1" }, logger),
      ).rejects.toThrow(/EADDRINUSE/);
    } finally {
      taken.close();
    }
  });
});
