# @repo/ui

Shared design tokens, native CSS, and React components built on Base UI. The web app imports the TypeScript source and the shared stylesheets.

## Commands

```sh
pnpm run check-types      # tsc --noEmit
pnpm run test             # vitest run (includes native stylesheet checks)
pnpm run tokens           # design-tokens/ → src/theme/generated/
```

Run them from `packages/ui`, or from anywhere with `pnpm --filter @repo/ui run <script>`. Each
generator has a `:check` twin that fails when the generated output is stale
(`pnpm --filter @repo/ui run tokens:check` and `icons:check`); CI runs both. The root
`pnpm check` does not include them, so run them when you touch tokens or icons.

## Structure

```
design-tokens/       The tokens: foundations/, color/ (palette/), components/, theme/, pipeline/
scripts/             token and icon generators
src/
  index.ts           Root barrel: import { Button } from "@repo/ui"
  components/        One folder per component, grouped by purpose
    actions/ forms/ inputs/ selection/ pickers/ data-display/ feedback/
    navigation/ overlays/ layout/ typography/ accessibility/
  icons/             Remix Icon components (generated into generated/ and providers/internal/), brand/, illustrations/, custom/, hooks/, internal/, providers/, types/
  theme/             provider/, hooks/, constants/, internal/, utils/, generated/
  utilities/         guards/, strings/, styling/, events/, color/, device/, responsive/, types/
  styles/            reset, native component CSS, keyframes and class selection
  assets/            Icon SVGs as components
```

A component folder holds its TSX, public types, internal parts and any slot or variant class selection. Shared styles live in `src/styles/` and reference the `--t-*` custom properties from the theme sheets.

## Conventions

- **Styling.** Use the native cascade in [the styling guide](../../docs/design/css.md). Keep shared component selectors in the UI package, and reference shared tokens for color, type, radius, shadow, spacing and motion.
- **Type.** `Text` and `Heading` props only (`size`, `color`, `weight`).
- **Client components.** Every `.tsx` starts with `"use client"`; compound parts (`Dialog.Root`) are used from client files.
- **Controlled props** follow Base UI: `value`/`onValueChange`, `checked`/`onCheckedChange`, `open`/`onOpenChange`.
- **Imports** inside the package are relative.

## Assets and notices

- Mascot artwork under `src/assets/mascot/` is derived from `page-mascot@0.1.0`; see
  `src/assets/mascot/README.md` and `src/assets/mascot/LICENSE`.
- Icons come from Remix Icon under the Remix Icon License v1.0 (saved at
  `docs/licenses/remix-icon-license.txt`); fonts are Noto under the SIL Open Font License.
- Full sources, terms and redistribution notes are in `THIRD_PARTY_NOTICES.md` and
  `docs/licenses/`.
