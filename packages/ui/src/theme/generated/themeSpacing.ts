// Generated from design-tokens/ by scripts/generate-theme-tokens.ts.
// Do not edit manually. Regenerate with: pnpm --filter @repo/ui run tokens.
export const themeSpacing = (...multiplicators: number[]): string =>
  multiplicators.map((multiplicator) => `${multiplicator * 4}px`).join(" ");
