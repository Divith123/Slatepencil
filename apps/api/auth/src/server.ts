import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import type { AddressInfo } from "node:net";
import type { App } from "./app.js";
import { describeError, type Logger } from "./log.js";

/** Fastify's default body limit. Bigger bodies are answered with 413. */
const BODY_LIMIT_BYTES = 1024 * 1024;
const DRAIN_LIMIT_BYTES = 32 * BODY_LIMIT_BYTES;

// A request that waits on the mail server sends nothing for a while; a shorter limit would cut it
// off. The same time bounds a connection a proxy keeps open between two requests.
const IDLE_TIMEOUT_MS = 60_000;

export interface RunningServer {
  readonly port: number | null;
  /** Stops taking connections and lets the requests in flight finish. */
  stop(): Promise<void>;
}

type Listener = { port: number; host: string } | { socketPath: string };

class BodyTooLarge extends Error {}
class BadRequest extends Error {}

function problem(statusCode: number, error: string, message: string): Response {
  return new Response(JSON.stringify({ statusCode, error, message }), {
    status: statusCode,
    headers: { "content-type": "application/json; charset=utf-8" },
  });
}

/**
 * The body of a request, or {@link BodyTooLarge} as soon as it passes the limit. What follows is read
 * and dropped, so the sender can finish and see the answer; a sender that goes on past
 * {@link DRAIN_LIMIT_BYTES} is cut off.
 */
function readBody(incoming: IncomingMessage): Promise<Buffer> {
  return new Promise((resolve, reject) => {
    if (Number(incoming.headers["content-length"] ?? 0) > BODY_LIMIT_BYTES) {
      reject(new BodyTooLarge());
      return;
    }
    const chunks: Buffer[] = [];
    let size = 0;
    let refused = false;
    incoming.on("data", (chunk: Buffer) => {
      size += chunk.length;
      if (size > DRAIN_LIMIT_BYTES) incoming.destroy();
      if (refused) return;
      if (size > BODY_LIMIT_BYTES) {
        refused = true;
        chunks.length = 0;
        reject(new BodyTooLarge());
        return;
      }
      chunks.push(chunk);
    });
    incoming.once("end", () => {
      if (!refused) resolve(Buffer.concat(chunks));
    });
    incoming.once("error", reject);
  });
}

async function toRequest(incoming: IncomingMessage): Promise<Request> {
  const headers = new Headers();
  for (let index = 0; index < incoming.rawHeaders.length; index += 2) {
    headers.append(incoming.rawHeaders[index] ?? "", incoming.rawHeaders[index + 1] ?? "");
  }
  const method = incoming.method ?? "GET";
  const url = `http://${incoming.headers.host ?? "localhost"}${incoming.url ?? "/"}`;
  if (!URL.canParse(url)) throw new BadRequest();
  if (method === "GET" || method === "HEAD") return new Request(url, { method, headers });
  return new Request(url, { method, headers, body: new Uint8Array(await readBody(incoming)) });
}

async function write(
  response: Response,
  outgoing: ServerResponse,
  closeConnection: boolean,
): Promise<void> {
  const headers: Record<string, string | string[]> = {};
  for (const [name, value] of response.headers) {
    if (name !== "set-cookie") headers[name] = value;
  }
  const cookies = response.headers.getSetCookie();
  if (cookies.length > 0) headers["set-cookie"] = cookies;
  if (closeConnection) headers["connection"] = "close";
  outgoing.writeHead(response.status, headers);
  // Every answer here is a small JSON or redirect document, so it is read whole.
  outgoing.end(Buffer.from(await response.arrayBuffer()));
}

/**
 * The HTTP server in front of an {@link App}. `port: 0` lets the system choose, for tests. Resolves
 * once the port is bound and rejects when it cannot be (for instance when it is taken).
 */
export function startServer(
  app: Pick<App, "handle">,
  options: Listener,
  logger: Logger,
): Promise<RunningServer> {
  const privateSocket = "socketPath" in options;
  let stopping = false;

  const serve = async (incoming: IncomingMessage, outgoing: ServerResponse): Promise<void> => {
    try {
      const response = await app.handle(
        await toRequest(incoming),
        privateSocket ? "127.0.0.1" : (incoming.socket.remoteAddress ?? null),
      );
      await write(response, outgoing, stopping);
    } catch (error) {
      if (error instanceof BadRequest) {
        await write(
          problem(400, "Bad Request", "The request address is not valid."),
          outgoing,
          true,
        );
        return;
      }
      if (error instanceof BodyTooLarge) {
        await write(
          problem(413, "Payload Too Large", "The request body is too large."),
          outgoing,
          stopping,
        );
        return;
      }
      logger.error("request failed", { error: describeError(error) });
      if (outgoing.headersSent) {
        outgoing.destroy();
        return;
      }
      await write(
        problem(500, "Internal Server Error", "Something went wrong. Try again in a moment."),
        outgoing,
        true,
      );
    }
  };

  const server = createServer((incoming, outgoing) => void serve(incoming, outgoing));
  server.timeout = IDLE_TIMEOUT_MS;
  server.keepAliveTimeout = IDLE_TIMEOUT_MS;
  server.headersTimeout = IDLE_TIMEOUT_MS + 5_000;

  return new Promise((resolve, reject) => {
    server.once("error", reject);
    const listening = () => {
      server.off("error", reject);
      server.on("error", (error) => logger.error("server failed", { error: describeError(error) }));
      const address = server.address() as AddressInfo | string | null;
      resolve({
        port: typeof address === "object" ? (address?.port ?? null) : null,
        stop: () =>
          new Promise<void>((done, fail) => {
            stopping = true;
            // A connection that finishes its request after this point is idle then, not now, so the
            // idle ones are closed again until the last one is gone.
            const sweep = setInterval(() => server.closeIdleConnections(), 25);
            server.close((error) => {
              clearInterval(sweep);
              if (error) fail(error);
              else done();
            });
            server.closeIdleConnections();
          }),
      });
    };
    if (privateSocket) server.listen(options.socketPath, listening);
    else server.listen(options.port, options.host, listening);
  });
}
