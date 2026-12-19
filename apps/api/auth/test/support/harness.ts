import { createApp, type App } from "../../src/app.js";
import type { AuthConfig } from "../../src/config.js";
import { silentLogger, type Logger } from "../../src/log.js";
import type { Mailer, MailMessage, MailResult } from "../../src/mail/types.js";

/** Synthetic: it signs the cookies of a throw-away database and protects nothing. */
export const TEST_SECRET = "synthetic-test-secret-for-a-throwaway-database-0123456789";
export const TEST_PASSWORD = "correct-horse-battery-9";

/** Collects what would have been mailed. Nothing in the tests has a transport that could send. */
export class CapturingMailer implements Mailer {
  readonly sent: MailMessage[] = [];

  send(message: MailMessage): Promise<MailResult> {
    this.sent.push(message);
    return Promise.resolve({ id: `captured-${this.sent.length}`, driver: "log" });
  }

  to(email: string): MailMessage[] {
    return this.sent.filter((message) => message.to === email);
  }

  /** The six-digit code of the latest message to `email`. */
  code(email: string): string {
    const message = this.to(email).at(-1);
    const code = message ? /\b\d{6}\b/.exec(`${message.subject}\n${message.text}`)?.[0] : undefined;
    if (!code) throw new Error(`no code was mailed to ${email}`);
    return code;
  }

  /** The first link in the latest message to `email`. */
  link(email: string): string {
    const link = /https?:\/\/\S+/.exec(this.to(email).at(-1)?.text ?? "")?.[0];
    if (!link) throw new Error(`no link was mailed to ${email}`);
    return link;
  }
}

/** What the tests and the cookie generator may change; everything else is fixed. */
export type ConfigOverrides = Partial<
  Pick<
    AuthConfig,
    | "isProd"
    | "trustedProxies"
    | "oauth"
    | "enabledSocialProviders"
    | "sso"
    | "redis"
    | "s3"
    | "databasePoolMax"
  >
>;

export function testConfig(databaseUrl: string, overrides: ConfigOverrides = {}): AuthConfig {
  const isProd = overrides.isProd ?? false;
  const web = isProd ? "https://app.example.test" : "http://localhost:3000";
  return {
    nodeEnv: "test",
    isProd,
    port: 0,
    host: "127.0.0.1",
    databaseUrl,
    databaseCaFile: undefined,
    databasePoolMax: 4,
    trustedProxies: [],
    betterAuth: {
      secret: TEST_SECRET,
      baseURL: isProd ? "https://api.example.test" : "http://localhost:4001",
      trustedOrigins: [web],
    },
    web: { url: web, hostname: new URL(web).hostname },
    oauth: {},
    enabledSocialProviders: [],
    redis: { enabled: false, url: "" },
    email: {
      driver: "log",
      from: "Slatepencil <no-reply@example.test>",
      resendApiKey: undefined,
      smtp: { host: undefined, port: 587, secure: false, user: undefined, pass: undefined },
    },
    sso: { adminEmails: [], trustedOrigins: [] },
    s3: { endpoint: "https://files.example.test", bucket: "workspace-assets" },
    ...overrides,
  };
}

export interface Booted {
  readonly config: AuthConfig;
  readonly app: App;
  readonly mail: CapturingMailer;
  /** A browser: its own cookie jar and its own client address, so rate limits never collide. */
  browser(): Browser;
  close(): Promise<void>;
}

let browsers = 0;

/** A private-range address no two browsers share. */
function nextAddress(): string {
  const n = browsers++;
  return `10.${(n >> 8) & 255}.${n & 255}.7`;
}

export function boot(config: AuthConfig, logger: Logger = silentLogger): Booted {
  const mail = new CapturingMailer();
  const app = createApp(config, { mailer: mail, logger });
  return {
    config,
    app,
    mail,
    browser: () => new Browser(app, config, nextAddress()),
    close: () => app.close(),
  };
}

/** Sends requests straight into the handler, keeping cookies the way a browser would. */
export class Browser {
  private readonly jar = new Map<string, string>();

  constructor(
    private readonly app: App,
    private readonly config: AuthConfig,
    readonly address: string,
  ) {}

  /** The `Cookie` header this browser would send now. */
  get cookieHeader(): string {
    return [...this.jar].map(([name, value]) => `${name}=${value}`).join("; ");
  }

  cookie(name: string): string | undefined {
    return this.jar.get(name);
  }

  async send(
    method: "GET" | "POST",
    path: string,
    options: { body?: unknown; headers?: Record<string, string>; origin?: string | null } = {},
  ): Promise<Response> {
    const headers = new Headers(options.headers);
    const origin = options.origin === undefined ? this.config.web.url : options.origin;
    if (origin !== null) headers.set("origin", origin);
    if (this.jar.size > 0 && !headers.has("cookie")) headers.set("cookie", this.cookieHeader);
    if (options.body !== undefined) headers.set("content-type", "application/json");
    const response = await this.app.handle(
      new Request(new URL(path, this.config.betterAuth.baseURL), {
        method,
        headers,
        ...(options.body === undefined ? {} : { body: JSON.stringify(options.body) }),
        redirect: "manual",
      }),
      this.address,
    );
    this.remember(response);
    return response;
  }

  post(path: string, body: unknown = {}): Promise<Response> {
    return this.send("POST", path, { body });
  }

  get(path: string): Promise<Response> {
    return this.send("GET", path);
  }

  private remember(response: Response): void {
    for (const line of response.headers.getSetCookie()) {
      const [pair = "", ...attributes] = line.split(";").map((part) => part.trim());
      const at = pair.indexOf("=");
      const name = pair.slice(0, at);
      const value = pair.slice(at + 1);
      const maxAge = attributes.find((attribute) => attribute.toLowerCase().startsWith("max-age="));
      if (value === "" || maxAge?.slice(8) === "0") this.jar.delete(name);
      else this.jar.set(name, value);
    }
  }
}

/** The response body as an object, empty when it is empty or `null`; tests read well-known fields from it. */
export async function jsonOf(response: Response): Promise<Record<string, unknown>> {
  const text = await response.text();
  return (text === "" ? null : (JSON.parse(text) as Record<string, unknown> | null)) ?? {};
}
