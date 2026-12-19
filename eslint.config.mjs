import js from "@eslint/js";
import { defineConfig, globalIgnores } from "eslint/config";
import reactHooks from "eslint-plugin-react-hooks";
import globals from "globals";
import tseslint from "typescript-eslint";

export default defineConfig(
  globalIgnores([
    "**/.astro/**",
    "**/.expo/**",
    "**/.turbo/**",
    "**/dist/**",
    "**/target/**",
    "**/reference/**",
    ".agents/**",
    ".kiro/**",
    "apps/api/parity/fixtures/**",
    "apps/web/src/routeTree.gen.ts",
    "apps/mobile/src/icons/generated.ts",
    "packages/ui/src/icons/generated/**",
    "packages/ui/src/icons/providers/internal/AllIcons.ts",
  ]),
  js.configs.recommended,
  {
    languageOptions: { globals: { ...globals.browser, ...globals.node } },
    rules: { "no-unused-vars": ["error", { argsIgnorePattern: "^_", varsIgnorePattern: "^_" }] },
  },
  {
    files: ["**/*.{ts,tsx,mts,cts}"],
    extends: [tseslint.configs.recommended],
    rules: {
      "@typescript-eslint/no-unused-vars": [
        "error",
        { argsIgnorePattern: "^_", varsIgnorePattern: "^_", caughtErrorsIgnorePattern: "^_" },
      ],
    },
  },
  {
    // Frozen parity adapters accept historical fixture shapes before emitting JSON.
    files: ["apps/api/parity/gen/{exams,mail,questions}.ts"],
    rules: { "@typescript-eslint/no-explicit-any": "off" },
  },
  {
    // Metro resolves this image's scale variants from the static asset path.
    files: ["apps/mobile/src/components/brand/mark.tsx"],
    rules: { "@typescript-eslint/no-require-imports": "off" },
  },
  {
    files: ["**/*.{tsx,jsx}"],
    plugins: { "react-hooks": reactHooks },
    rules: { "react-hooks/rules-of-hooks": "error" },
  },
);
