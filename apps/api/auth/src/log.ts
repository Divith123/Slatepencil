type Level = "info" | "warn" | "error";
type Fields = Record<string, string | number | boolean | undefined>;

export interface Logger {
  info(message: string, fields?: Fields): void;
  warn(message: string, fields?: Fields): void;
  error(message: string, fields?: Fields): void;
}

/**
 * One line per event, JSON in production so the platform can index the fields, plain text while
 * developing. Callers pass only what is safe to print: this process never logs a request body,
 * a header, a cookie, a query string or a message it was about to send.
 */
export function createLogger(options: { json: boolean; write?: (line: string) => void }): Logger {
  const write = options.write ?? ((line: string) => process.stderr.write(`${line}\n`));
  const emit = (level: Level, message: string, fields: Fields = {}) => {
    const time = new Date().toISOString();
    if (options.json) {
      write(JSON.stringify({ time, level, message, ...fields }));
      return;
    }
    const detail = Object.entries(fields)
      .filter(([, value]) => value !== undefined)
      .map(([key, value]) => `${key}=${value}`)
      .join(" ");
    write(`${time} ${level.toUpperCase()} ${message}${detail ? ` ${detail}` : ""}`);
  };
  return {
    info: (message, fields) => emit("info", message, fields),
    warn: (message, fields) => emit("warn", message, fields),
    error: (message, fields) => emit("error", message, fields),
  };
}

export const silentLogger: Logger = { info: () => {}, warn: () => {}, error: () => {} };

/** `what.name: what.message` for an error, never its stack, cause or any attached data. */
export function describeError(error: unknown): string {
  if (error instanceof Error) return `${error.name}: ${error.message}`.slice(0, 300);
  return typeof error === "string" ? error.slice(0, 300) : "non-error value thrown";
}
