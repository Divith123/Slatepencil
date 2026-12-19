# Styling with native CSS

The web portal loads the component styles and light and dark themes from `@repo/ui` and keeps
its layouts in its own stylesheet. The public site (`apps/site`) is a single static Astro page
with its own small stylesheet in `apps/site/src/styles/globals.css`. React selects classes for
component parts, variants, and UI state. Keep static web styles in CSS files and
pass runtime values as custom properties. React Native uses `StyleSheet.create`.
The browser handles the cascade, media queries, pseudo-classes, and data attribute selectors.

## Stylesheets

| Source                                                   | Purpose                                                                |
| -------------------------------------------------------- | ---------------------------------------------------------------------- |
| `packages/ui/design-tokens/`                             | Source values for shared colors, type, spacing, and motion             |
| `@repo/ui/theme-light.css` and `@repo/ui/theme-dark.css` | Generated `--t-*` custom properties                                    |
| `packages/ui/src/styles/components/`                     | Shared component rules grouped by related components, in cascade order |
| `@repo/ui/fonts.css`                                     | Noto faces and script-specific font stacks                             |
| `@repo/ui/styles.css`                                    | Element reset, shared component styles, and shared keyframes           |
| `apps/web/src/styles/utilities.css`                      | Portal layouts and print styles                                        |
| `apps/site/src/styles/globals.css`                       | Public site layout and editorial styles                                |

The layer order is `base, ui`, then `ui.reset, ui.base, ui.tokens, ui.recipes, ui.utilities`.
Declare it before adding rules to an independently bundled stylesheet. Shared components sit
in `ui.recipes`. Place app layout overrides in `ui.utilities`. Keep existing state selectors
and the appropriate cascade layer when changing a rule. Use the existing `--t-*` variables
directly so scoped and system color-scheme changes still apply.

Use shared components for UI behavior and typography. Add descriptive CSS classes for new
layouts, and join conditional classes with `cx` from `@repo/ui/class-names`. For breakpoints,
use the existing widths in rem (30, 48, 64, 90, and 110.5). Use custom properties for values
calculated at runtime.

Run `pnpm check-design` and the relevant workspace build after changing styles.
