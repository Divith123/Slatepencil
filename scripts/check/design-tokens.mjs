#!/usr/bin/env node
/**
 * Keep the palette, typography and component styles in the shared UI package.
 * The web portal loads the shared CSS and its own layered layout styles. The public site is
 * a standalone static page with its own small stylesheet, so it is not checked here.
 */
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const REPO = fileURLToPath(new URL("../..", import.meta.url));
const UI_PKG = join(REPO, "packages/ui/package.json");
const LAYOUTS = ["apps/web/src/main.tsx"];

const SCAN_ROOTS = ["apps/web/src", "packages/ui/src"];
const EXT = new Set([".ts", ".tsx", ".css"]);
const IGNORED_DIRS = new Set(["node_modules", ".next", ".turbo"]);
/** `--name:` in a stylesheet or a theme prop. */
const TOKEN_DECLARATION =
  /(?<![\w-])--(?:color|neutral|gray|grey|accent|brand|ink|surface|status|spacing|radius|shadow|type|font|text|line|duration|motion|animation|breakpoint|z-index)[\w-]*\s*[:]/;
const FONT_DECLARATION = /(?:^|[^-])font-family\s*:/i;
/** Directives only Tailwind understands. */
const PLAIN_CSS_LAYERS = "@layer ui.reset, ui.base, ui.tokens, ui.recipes, ui.utilities;";
const TAILWIND_DIRECTIVE =
  /@import\s+["']tailwindcss|@tailwind\b|@apply\b|@theme\b|@utility\b|@source\b|@custom-variant\b/;
const INLINE_TYPOGRAPHY =
  /\b(?:fontSize|fontWeight|fontFamily|lineHeight|letterSpacing|textTransform)\s*:/;
/** Raw colour literals; `var(--t-…)` token references are the way to colour. */
const RAW_COLOR = /#[0-9a-fA-F]{3,8}\b|\b(?:rgb|rgba|hsl|hsla|oklch)\s*\(/;
const FORBIDDEN_IMPORT = /(?:from|import)\s*["']@byonedot\//;
const RAW_BREAKPOINT = /["']@media \((?:max|min)-width: [\d.]+px\)["']/;
const RAW_LINE_WIDTH = /\bborder\w*Width:\s*["'][12]px["']|["'][12]px (?:solid|dashed|dotted)\b/;
const errors = [];

function walk(dir, out = []) {
  for (const entry of readdirSync(dir)) {
    const p = join(dir, entry);
    if (statSync(p).isDirectory()) {
      if (!IGNORED_DIRS.has(entry)) walk(p, out);
    } else if (EXT.has(entry.slice(entry.lastIndexOf(".")))) out.push(p);
  }
  return out;
}

const stripComments = (src) =>
  src.replace(/\/\*[\s\S]*?\*\//g, "").replace(/(^|[^:])\/\/[^\n]*/g, "$1");

for (const root of SCAN_ROOTS) {
  for (const file of walk(join(REPO, root))) {
    const rel = relative(REPO, file);
    const src = stripComments(readFileSync(file, "utf8"));
    const inApp = root.startsWith("apps/");
    let inPresets = false;
    src.split("\n").forEach((line, i) => {
      const at = `${rel}:${i + 1}`;
      if (inApp && !rel.endsWith("/fonts.css") && TOKEN_DECLARATION.test(line)) {
        errors.push(`${at} declares a design token: reference @ui's, not a local one`);
      }
      if (inApp && INLINE_TYPOGRAPHY.test(line)) {
        errors.push(
          `${at} styles type outside @repo/ui: use Text / Heading props, or a marketing text style on the site`,
        );
      }
      if (
        inApp &&
        !rel.endsWith("/fonts.css") &&
        FONT_DECLARATION.test(line) &&
        !/font-family:\s*var\(--t-[\w-]+\)/i.test(line)
      ) {
        errors.push(`${at} declares a font-family: the typeface lives in @ui`);
      }
      // Preset swatch arrays are product data (the choices a user picks),
      // not style declarations — hex values are their whole point.
      if (/\w_PRESETS\s*=/.test(line)) inPresets = true;
      if (inApp && !inPresets && RAW_COLOR.test(line)) {
        errors.push(`${at} hardcodes a colour: use a @repo/ui token instead`);
      }
      if (inPresets && line.includes("];")) inPresets = false;
      if (inApp && RAW_BREAKPOINT.test(line)) {
        errors.push(
          `${at} writes a raw breakpoint: use the shared breakpoint in rem in the stylesheet`,
        );
      }
      if (inApp && RAW_LINE_WIDTH.test(line)) {
        errors.push(
          `${at} writes a line width in px: use the borderWidths token (default, selected, focused)`,
        );
      }
      if (FORBIDDEN_IMPORT.test(line)) {
        errors.push(`${at} imports the retired design system (@byonedot/*)`);
      }
    });
  }
}

/* 6: every hand-written stylesheet of @repo/ui opens with the full layer order (a bundler can hoist
   an imported sheet above its importer, so each one must carry it) and keeps its rules in a `ui`
   sub-layer. The generated theme sheets carry the order too; their `--t-*` values stay unlayered. */
const LAYER_ORDER = "@layer base, ui;";
for (const file of walk(join(REPO, "packages/ui/src"))) {
  if (!file.endsWith(".css") || file.includes("/theme/generated/")) continue;
  const src = stripComments(readFileSync(file, "utf8")).trim();
  if (!src.startsWith(LAYER_ORDER) || !/^@layer ui\.[\w.]+ \{/m.test(src)) {
    errors.push(
      `${relative(REPO, file)} must open with \`${LAYER_ORDER}\` and wrap its rules in a \`@layer ui.… { … }\` sub-layer`,
    );
  }
}

/* The web packages use native stylesheets with a shared cascade. */
for (const root of SCAN_ROOTS) {
  for (const file of walk(join(REPO, root))) {
    const rel = relative(REPO, file);
    if (file.endsWith(".module.css")) {
      errors.push(`${rel} is a CSS module: use the shared CSS cascade`);
    }
    if (
      file.endsWith(".css") &&
      TAILWIND_DIRECTIVE.test(stripComments(readFileSync(file, "utf8")))
    ) {
      errors.push(`${rel} uses a Tailwind directive: the apps use native CSS`);
    }
  }
}
for (const workspace of [
  "package.json",
  ...["apps", "packages"].flatMap((dir) =>
    readdirSync(join(REPO, dir)).map((name) => `${dir}/${name}/package.json`),
  ),
]) {
  if (!existsSync(join(REPO, workspace))) continue;
  const pkg = JSON.parse(readFileSync(join(REPO, workspace), "utf8"));
  for (const name of Object.keys({
    ...pkg.dependencies,
    ...pkg.devDependencies,
    ...pkg.peerDependencies,
  })) {
    if (/^(?:tailwindcss|@tailwindcss\/|tailwind-merge$)/.test(name)) {
      errors.push(`${workspace} depends on ${name}: the apps use native CSS`);
    }
  }
}
for (const app of ["apps/web"]) {
  const entry = join(REPO, app, "src/styles/utilities.css");
  if (
    !existsSync(entry) ||
    !stripComments(readFileSync(entry, "utf8")).includes(PLAIN_CSS_LAYERS)
  ) {
    errors.push(`${app}/src/styles/utilities.css must declare the shared layer order`);
  }
}

/* 4a: @repo/ui still exports its stylesheets. */
const uiPkg = JSON.parse(readFileSync(UI_PKG, "utf8"));
for (const subpath of ["./styles.css", "./theme-light.css", "./theme-dark.css", "./fonts.css"]) {
  if (!(subpath in (uiPkg.exports ?? {}))) {
    errors.push(`packages/ui/package.json must export "${subpath}"`);
  }
}

/* 4b: each root layout loads each stylesheet exactly once. */
for (const rel of LAYOUTS) {
  const layout = readFileSync(join(REPO, rel), "utf8");
  for (const spec of [
    "@repo/ui/styles.css",
    "@repo/ui/theme-light.css",
    "@repo/ui/theme-dark.css",
    "@repo/ui/fonts.css",
    "/styles/utilities.css",
  ]) {
    if (
      (layout.match(new RegExp(spec.replace(/[.*+?^$${}()|[\]\\]/g, "\\$&"), "g")) || []).length !==
      1
    ) {
      errors.push(`${rel} must import ${spec} exactly once`);
    }
  }
}

/* 8: the mobile palette is generated from the theme sheets (apps/mobile/scripts/generate-palette.mjs,
 *    held by `pnpm --filter mobile run palette:check`), so there is nothing to compare here. */

if (errors.length) {
  console.error(`check-design-tokens FAILED (${errors.length}):\n`);
  for (const e of errors) console.error("  ✗ " + e);
  console.error("\nFix: delete the local value and reference @repo/ui's token instead.");
  process.exit(1);
}
console.log("check-design-tokens OK: @repo/ui is the single palette + typeface source.");
