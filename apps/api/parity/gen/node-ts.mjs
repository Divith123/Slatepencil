// Lets Node run the legacy TypeScript the way the API imports it: a relative `./x.js` import is the
// file `./x.ts`. Used with `node --import ../gen/node-ts.mjs ../gen/institution-files.ts`
// because `Buffer.from(text, "base64")` and `Buffer` in general read differently under Bun, and the
// legacy API runs on Node.
import { register } from "node:module";

register(
  "data:text/javascript," +
    encodeURIComponent(`
      import { existsSync } from "node:fs";
      import { fileURLToPath } from "node:url";
      export async function resolve(specifier, context, next) {
        if (specifier.startsWith(".") && specifier.endsWith(".js") && context.parentURL) {
          const ts = new URL(specifier.replace(/\\.js$/, ".ts"), context.parentURL);
          if (existsSync(fileURLToPath(ts))) return next(ts.href, context);
        }
        return next(specifier, context);
      }
    `),
);
