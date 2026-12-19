import { createListeners } from "../browser/listeners";

/** The API answers on the page's own origin (the Rust BFF in production, the dev proxy otherwise). */
export const API_URL = "";

/** The header that tells the API which institution this tab is showing. */
const WORKSPACE_HEADER = "x-workspace-id";

/**
 * The institution the page in this tab was drawn for. Every call from the browser names it, so if
 * the account has since moved to another institution in another tab, the API refuses the call
 * instead of reading or changing the wrong one.
 */
let shownWorkspace: string | null = null;

export function setShownWorkspace(workspaceId: string | null): void {
  shownWorkspace = workspaceId;
}

const staleListeners = createListeners();
let stale = false;

/** Notes that this tab shows an institution the account no longer works in. */
export function markTabStale(): void {
  if (stale) return;
  stale = true;
  staleListeners.emit();
}

export const subscribeToStaleTab = staleListeners.subscribe;
export const isTabStale = (): boolean => stale;

const RETRIES = 6;
const RETRY_DELAY_MS = 250;

export class ApiUnavailableError extends Error {
  constructor() {
    super("API unavailable after retries");
    this.name = "ApiUnavailableError";
  }
}

/** The statuses a restarting or briefly unreachable API gives; any other status is an answer, and asking again cannot change it. */
const TRANSIENT_STATUSES: ReadonlySet<number> = new Set([502, 503, 504]);

/**
 * GETs the API with the session cookie, retrying while it is restarting. A 401 returns
 * `onUnauthorized`; other client refusals return `undefined`. Server and connection failures throw so
 * route guards cannot mistake an unavailable API for a signed-out account, missing workspace, or
 * missing permission.
 */
export async function getFromApi<T>(
  path: string,
  parse: (payload: unknown) => T,
  onUnauthorized: T,
): Promise<T | undefined> {
  for (let attempt = 0; attempt < RETRIES; attempt += 1) {
    let response: Response | undefined;
    try {
      response = await fetch(`${API_URL}${path}`, {
        credentials: "include",
        cache: "no-store",
        headers: shownWorkspace === null ? {} : { [WORKSPACE_HEADER]: shownWorkspace },
      });
    } catch {
      // Connection refused while the API restarts; the next attempt follows.
    }
    if (response) {
      if (response.status === 401) return onUnauthorized;
      if (response.ok) return parse(await response.json());
      if (!TRANSIENT_STATUSES.has(response.status)) {
        if (response.status >= 500) throw new Error(`API request failed (${response.status})`);
        return undefined;
      }
    }
    if (attempt < RETRIES - 1) {
      await new Promise((resolve) => setTimeout(resolve, RETRY_DELAY_MS * 2 ** attempt));
    }
  }
  throw new ApiUnavailableError();
}

/** Plain reads of one address that are still on their way, so a second ask joins the first. */
const reads = new Map<string, Promise<Response>>();

/**
 * Calls the API from the browser with the session cookie; JSON in, a raw `Response` out. The JSON
 * content type goes out only with a body: the server refuses an empty body that claims to be JSON.
 * Two plain reads of the same address at the same moment, such as two parts of a page that both
 * need the same list, share one request; each caller still gets a response of its own to read.
 */
export function callApi(path: string, init: RequestInit = {}): Promise<Response> {
  if (Object.keys(init).length > 0) return send(path, init);

  const key = `${shownWorkspace ?? ""}\n${path}`;
  let shared = reads.get(key);
  if (!shared) {
    shared = send(path, init).finally(() => reads.delete(key));
    reads.set(key, shared);
  }
  return shared.then((response) => response.clone());
}

async function send(path: string, init: RequestInit): Promise<Response> {
  const response = await fetch(`${API_URL}${path}`, {
    credentials: "include",
    cache: "no-store",
    ...init,
    headers: {
      ...(init.body === undefined ? {} : { "content-type": "application/json" }),
      ...(shownWorkspace === null ? {} : { [WORKSPACE_HEADER]: shownWorkspace }),
      ...init.headers,
    },
  });
  if (response.status === 409) await noteIfStale(response.clone());
  return response;
}

/** A 409 that says the account has moved to another institution is what makes a tab stale. */
async function noteIfStale(response: Response): Promise<void> {
  try {
    const body: unknown = await response.json();
    if ((body as { code?: unknown } | null)?.code === "workspace-changed") markTabStale();
  } catch {
    // Not JSON, so not that refusal.
  }
}

/**
 * A caller for one area of the API (`/v1/staff`): it takes a path under that address, and
 * returns the response or throws the API's own words, or `fallback` when it gave none. Each module
 * makes its own once and uses it for every request it sends.
 */
export function apiArea(base: string, fallback: string) {
  return async (path: string, init?: RequestInit): Promise<Response> => {
    const response = await callApi(`${base}${path}`, init);
    if (!response.ok) throw await readFailure(response, fallback);
    return response;
  };
}

/**
 * The API's own words when it gave any, so a refusal reaches the person as written. A refusal that
 * lists several things to put right arrives as lines, which are read together.
 */
export async function readFailure(response: Response, fallback: string): Promise<Error> {
  try {
    const body: unknown = await response.json();
    const message = (body as { message?: unknown } | null)?.message;
    if (typeof message === "string" && message !== "") return new Error(message);
    if (Array.isArray(message)) {
      const lines = message.filter(
        (line): line is string => typeof line === "string" && line !== "",
      );
      if (lines.length > 0) return new Error(lines.join(" "));
    }
  } catch {
    // The body was not JSON; the fallback below is the best that can be said.
  }
  return new Error(fallback);
}

/** Query text for the fields that are set: `?q=ash&limit=20`, or nothing when none is. */
export function queryText(params: Record<string, string | number | undefined>): string {
  const search = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== "") search.set(key, String(value));
  }
  const text = search.toString();
  return text === "" ? "" : `?${text}`;
}
