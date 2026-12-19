import { describe, expect, it } from "vitest";
import { ConfigError, loadConfig, type Env } from "../src/config.js";

const SECRET = "0123456789abcdef0123456789abcdef-synthetic";
const PASSWORD = "db-password-synthetic";

const minimal: Env = {
  BETTER_AUTH_SECRET: SECRET,
  BETTER_AUTH_URL: "http://localhost:4001",
  DATABASE_URL: `postgres://app:${PASSWORD}@localhost:5432/app?sslmode=require`,
};

const production: Env = {
  ...minimal,
  NODE_ENV: "production",
  BETTER_AUTH_URL: "https://api.example.test",
  WEB_URL: "https://app.example.test",
  EMAIL_DRIVER: "smtp",
  SMTP_HOST: "smtp.example.test",
  SMTP_USER: "mailer",
  SMTP_PASS: "mailer-password-synthetic",
};

function refused(env: Env): string {
  try {
    loadConfig(env);
  } catch (error) {
    expect(error).toBeInstanceOf(ConfigError);
    const message = (error as Error).message;
    for (const value of [SECRET, PASSWORD, "mailer-password-synthetic"]) {
      expect(message).not.toContain(value);
    }
    return message;
  }
  throw new Error("the environment was accepted");
}

describe("a working environment", () => {
  it("uses the sign-in database credentials when provided in the shared environment", () => {
    const authUrl = "postgres://sign_in@localhost/slatepencil";
    expect(loadConfig({ ...minimal, AUTH_DATABASE_URL: authUrl }).databaseUrl).toBe(authUrl);
    expect(loadConfig(minimal).databaseUrl).toBe(minimal.DATABASE_URL);
    expect(refused({ ...minimal, AUTH_DATABASE_URL: "mysql://x@localhost/db" })).toMatch(
      /AUTH_DATABASE_URL/,
    );
  });

  it("loads with the defaults the legacy API used", () => {
    const config = loadConfig(minimal);
    expect(config.nodeEnv).toBe("development");
    expect(config.isProd).toBe(false);
    expect(config.port).toBe(4001);
    expect(config.host).toBe("127.0.0.1");
    expect(config.databasePoolMax).toBe(1);
    expect(config.betterAuth.secret).toBe(SECRET);
    expect(config.betterAuth.baseURL).toBe("http://localhost:4001");
    expect(config.betterAuth.trustedOrigins).toEqual(["http://localhost:3000"]);
    expect(config.web).toEqual({ url: "http://localhost:3000", hostname: "localhost" });
    expect(config.email.driver).toBe("log");
    expect(config.redis.enabled).toBe(false);
    expect(config.enabledSocialProviders).toEqual([]);
  });

  it("queues development on one connection and gives other modes ten", () => {
    expect(loadConfig({ ...minimal, NODE_ENV: "test" }).databasePoolMax).toBe(10);
    expect(loadConfig({ ...minimal, DATABASE_POOL_MAX: "4" }).databasePoolMax).toBe(4);
    expect(loadConfig(minimal).databaseCaFile).toBeUndefined();
    expect(loadConfig({ ...minimal, DATABASE_CA_FILE: "/etc/ssl/db-ca.pem" }).databaseCaFile).toBe(
      "/etc/ssl/db-ca.pem",
    );
  });

  it("reads origins, proxies, providers and the SSO gate", () => {
    const config = loadConfig({
      ...minimal,
      BETTER_AUTH_TRUSTED_ORIGINS: "https://a.example.test/, https://b.example.test",
      WEB_URL: "https://app.example.test/some/path",
      TRUSTED_PROXIES: "10.0.0.0/8, ::1",
      GOOGLE_CLIENT_ID: "id",
      GOOGLE_CLIENT_SECRET: "secret",
      SSO_ADMIN_EMAILS: "Admin@Example.test",
      SSO_TRUSTED_ORIGINS: "https://idp.example.test/",
      REDIS_URL: "redis://localhost:6379",
    });
    expect(config.betterAuth.trustedOrigins).toEqual([
      "https://a.example.test",
      "https://b.example.test",
      "https://app.example.test",
    ]);
    expect(config.trustedProxies).toEqual(["10.0.0.0/8", "::1"]);
    expect(config.enabledSocialProviders).toEqual(["google"]);
    expect(config.sso).toEqual({
      adminEmails: ["admin@example.test"],
      trustedOrigins: ["https://idp.example.test"],
    });
    expect(config.redis).toEqual({ enabled: true, url: "redis://localhost:6379" });
  });

  it("accepts a production environment that can deliver mail", () => {
    const config = loadConfig(production);
    expect(config.isProd).toBe(true);
    expect(config.email.driver).toBe("smtp");
    expect(config.databasePoolMax).toBe(10);
  });
});

describe("a broken environment stops the process with the name of the variable", () => {
  it("requires BETTER_AUTH_SECRET, of at least 32 characters", () => {
    const { BETTER_AUTH_SECRET: _omitted, ...without } = minimal;
    expect(refused(without)).toMatch(/BETTER_AUTH_SECRET is not set/);
    expect(refused({ ...minimal, BETTER_AUTH_SECRET: "   " })).toMatch(/BETTER_AUTH_SECRET/);
    expect(refused({ ...minimal, BETTER_AUTH_SECRET: "too-short" })).toMatch(
      /BETTER_AUTH_SECRET must be at least 32 characters/,
    );
  });

  it("requires the database and the public address", () => {
    const { DATABASE_URL: _database, ...noDatabase } = minimal;
    const { BETTER_AUTH_URL: _url, ...noUrl } = minimal;
    expect(refused(noDatabase)).toMatch(/DATABASE_URL is not set/);
    expect(refused(noUrl)).toMatch(/BETTER_AUTH_URL is not set/);
    expect(refused({ ...minimal, DATABASE_URL: "mysql://x@localhost/db" })).toMatch(/DATABASE_URL/);
    expect(refused({ ...minimal, BETTER_AUTH_URL: "localhost:4001" })).toMatch(/BETTER_AUTH_URL/);
    expect(refused({ ...minimal, WEB_URL: "not a url" })).toMatch(/WEB_URL/);
  });

  it("checks numbers, ranges and lists", () => {
    expect(refused({ ...minimal, PORT: "many" })).toMatch(/PORT must be a whole number/);
    expect(refused({ ...minimal, PORT: "70000" })).toMatch(/PORT must be between/);
    expect(refused({ ...minimal, DATABASE_POOL_MAX: "0" })).toMatch(/between 1 and 100/);
    expect(refused({ ...minimal, DATABASE_POOL_MAX: "500" })).toMatch(/between 1 and 100/);
    expect(refused({ ...minimal, TRUSTED_PROXIES: "10.0.0.1/99" })).toMatch(/TRUSTED_PROXIES/);
    expect(refused({ ...minimal, TRUSTED_PROXIES: "a-hostname" })).toMatch(/TRUSTED_PROXIES/);
    expect(refused({ ...minimal, REDIS_URL: "redis//missing-colon" })).toMatch(/REDIS_URL/);
  });

  it("wants both halves of a provider's credentials, or neither", () => {
    expect(refused({ ...minimal, APPLE_CLIENT_ID: "id" })).toMatch(
      /APPLE_CLIENT_ID and APPLE_CLIENT_SECRET must both be set/,
    );
    expect(refused({ ...minimal, MICROSOFT_CLIENT_SECRET: "secret" })).toMatch(/MICROSOFT_CLIENT/);
  });
});

describe("mail never goes out by accident", () => {
  it("keeps the log driver out of production, where nobody could verify an address", () => {
    expect(refused({ ...production, EMAIL_DRIVER: "log" })).toMatch(
      /Production needs smtp or resend/,
    );
    const { EMAIL_DRIVER: _driver, ...unset } = production;
    expect(refused(unset)).toMatch(/EMAIL_DRIVER is not set/);
  });

  it("refuses the console driver, which printed codes and links", () => {
    expect(refused({ ...minimal, EMAIL_DRIVER: "console" })).toMatch(/prints sign-in codes/);
    expect(refused({ ...minimal, EMAIL_DRIVER: "carrier-pigeon" })).toMatch(/must be one of/);
  });

  it("asks for the credentials of the transport it is told to use", () => {
    expect(refused({ ...minimal, EMAIL_DRIVER: "resend" })).toMatch(/RESEND_API_KEY/);
    expect(refused({ ...minimal, EMAIL_DRIVER: "smtp" })).toMatch(/SMTP_HOST is not set/);
    expect(
      loadConfig({ ...minimal, EMAIL_DRIVER: "resend", RESEND_API_KEY: "key" }).email.driver,
    ).toBe("resend");
  });
});
