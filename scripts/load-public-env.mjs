import { existsSync, readFileSync } from "node:fs";
import { parseEnv } from "node:util";

const path = new URL("../.env", import.meta.url);

if (existsSync(path)) {
  const values = parseEnv(readFileSync(path, "utf8"));
  for (const [name, value] of Object.entries(values)) {
    if (/^(PUBLIC_|EXPO_PUBLIC_|SLATEPENCIL_DESKTOP_URL$)/.test(name)) {
      process.env[name] ??= value;
    }
  }
}
