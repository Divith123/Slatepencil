# @repo/typescript-config

Shared TypeScript configuration presets. There is nothing to build or run here; packages extend
the JSON files directly.

| File                 | Use for                                     | What it sets                                                                                                                                   |
| -------------------- | ------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| `base.json`          | Node libraries and tooling                  | Strict mode, `NodeNext` modules and resolution, ES2022 target, DOM libraries, `noUncheckedIndexedAccess`, isolated modules, declaration output |
| `react-library.json` | React component packages such as `@repo/ui` | Everything in `base.json` plus `jsx: "react-jsx"`                                                                                              |
| `vite-app.json`      | Vite apps such as `apps/web`                | `base.json` with `ESNext` modules, `Bundler` resolution, `react-jsx`, `noEmit` and `vite/client` types                                         |

## Usage

Add `"@repo/typescript-config": "workspace:*"` to the package's `devDependencies`, then extend a
preset in its `tsconfig.json`:

```json
{
  "extends": "@repo/typescript-config/react-library.json",
  "compilerOptions": { "rootDir": "src", "outDir": "dist" },
  "include": ["src"]
}
```

`apps/web` extends `vite-app.json`, `packages/ui` extends `react-library.json`, and
`packages/i18n` extends `base.json`. The mobile app has its own tsconfig for Expo.
