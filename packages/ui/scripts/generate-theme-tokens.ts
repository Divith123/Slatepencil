import { spawnSync } from "node:child_process";
import { existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { MAIN_COLOR_TOKENS } from "../design-tokens/color/mainColors";
import { DESIGN_TOKENS } from "../design-tokens/designTokens";
import { buildMainColorNames } from "../design-tokens/pipeline/typescript/buildMainColorNames";
import { buildThemeConstants } from "../design-tokens/pipeline/typescript/buildThemeConstants";
import { buildThemeCss } from "../design-tokens/pipeline/css/buildThemeCss";
import { buildThemeCommon } from "../design-tokens/pipeline/typescript/buildThemeCommon";
import { buildThemeCssVariables } from "../design-tokens/pipeline/css/buildThemeCssVariables";
import { buildThemeSpacing } from "../design-tokens/pipeline/typescript/buildThemeSpacing";
import { buildThemeSubtreeConstant } from "../design-tokens/pipeline/typescript/buildThemeSubtreeConstant";
import { buildThemeTypes } from "../design-tokens/pipeline/typescript/buildThemeTypes";
import { collectLeaves } from "../design-tokens/pipeline/tree/collectLeaves";
import { THEME_COMMON_ROOT_KEYS } from "../design-tokens/theme/themeCommonRootKeys";
import { THEME_CSS_FILE_NAME_BY_SCHEME } from "../design-tokens/theme/themeCssFileNameByScheme";

const packageRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const themeDirectory = resolve(packageRoot, "src/theme/generated");

const leaves = collectLeaves(DESIGN_TOKENS);

const sourceOutputs = [
  {
    path: resolve(themeDirectory, THEME_CSS_FILE_NAME_BY_SCHEME.light),
    content: buildThemeCss({ leaves, scheme: "light" }),
  },
  {
    path: resolve(themeDirectory, THEME_CSS_FILE_NAME_BY_SCHEME.dark),
    content: buildThemeCss({ leaves, scheme: "dark" }),
  },
  {
    path: resolve(themeDirectory, "themeCssVariables.ts"),
    content: buildThemeCssVariables(leaves),
  },
  {
    path: resolve(themeDirectory, "themeTypes.ts"),
    content: buildThemeTypes(leaves),
  },
  {
    path: resolve(themeDirectory, "themeSpacing.ts"),
    content: buildThemeSpacing(leaves),
  },
  {
    path: resolve(themeDirectory, "constants/ThemeLight.ts"),
    content: buildThemeConstants({ leaves, scheme: "light" }),
  },
  {
    path: resolve(themeDirectory, "constants/ThemeDark.ts"),
    content: buildThemeConstants({ leaves, scheme: "dark" }),
  },
  {
    path: resolve(themeDirectory, "constants/ThemeCommon.ts"),
    content: buildThemeCommon({ leaves, rootKeys: THEME_COMMON_ROOT_KEYS }),
  },
  {
    path: resolve(themeDirectory, "constants/MainColorNames.ts"),
    content: buildMainColorNames(Object.keys(MAIN_COLOR_TOKENS)),
  },
  {
    path: resolve(themeDirectory, "constants/Animation.ts"),
    content: buildThemeSubtreeConstant({
      leaves,
      rootKey: "animation",
      scheme: "light",
      exportName: "ANIMATION",
    }),
  },
  {
    path: resolve(themeDirectory, "constants/GrayScaleLight.ts"),
    content: buildThemeSubtreeConstant({
      leaves,
      rootKey: "grayScale",
      scheme: "light",
      exportName: "GRAY_SCALE_LIGHT",
    }),
  },
  {
    path: resolve(themeDirectory, "constants/GrayScaleDark.ts"),
    content: buildThemeSubtreeConstant({
      leaves,
      rootKey: "grayScale",
      scheme: "dark",
      exportName: "GRAY_SCALE_DARK",
    }),
  },
];

const isCheckMode = process.argv.includes("--check");
const outputPaths = sourceOutputs.map(({ path }) => path);

const readIfPresent = (path: string) =>
  existsSync(path) ? readFileSync(path, "utf-8") : undefined;

const writeAndFormatOutputs = () => {
  for (const { path, content } of sourceOutputs) {
    writeFileSync(path, content, "utf-8");
  }

  // Prettier formats CSS and TypeScript, so the committed artifacts are
  // its output rather than the builders'.
  const formatResult = spawnSync("pnpm", ["exec", "prettier", "--write", ...outputPaths], {
    cwd: packageRoot,
    stdio: "inherit",
  });
  if (formatResult.status !== 0) {
    throw new Error("Prettier failed on the generated theme files");
  }
};

// Formatting has to happen on the real paths, because Prettier resolves the
// repository configuration from the file location, so check mode restores
// what was there rather than leaving the working tree edited.
const committedContents = isCheckMode ? outputPaths.map(readIfPresent) : [];

const restoreCommittedOutputs = () => {
  for (const [index, path] of outputPaths.entries()) {
    const committedContent = committedContents[index];
    if (committedContent === undefined) {
      rmSync(path, { force: true });
      continue;
    }
    writeFileSync(path, committedContent, "utf-8");
  }
};

let staleOutputPaths: string[] = [];

if (isCheckMode) {
  try {
    writeAndFormatOutputs();
    staleOutputPaths = outputPaths.filter(
      (path, index) => readIfPresent(path) !== committedContents[index],
    );
  } finally {
    restoreCommittedOutputs();
  }
} else {
  writeAndFormatOutputs();
}

if (staleOutputPaths.length > 0) {
  process.stderr.write(
    `::error::Generated theme artifacts are stale: ${staleOutputPaths
      .map((path) => relative(packageRoot, path))
      .join(", ")}. Run: pnpm --filter @repo/ui run tokens\n`,
  );
  process.exit(1);
}

console.log(`Generated theme artifacts from ${leaves.length} design tokens.`);
