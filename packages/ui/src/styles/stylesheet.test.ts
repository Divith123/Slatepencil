import { describe, expect, test } from "vitest";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

import { slotClasses, variantClasses } from "./component-classes";

const source = join(import.meta.dirname, "..");
const theme = ["light", "dark"].map((scheme) =>
  readFileSync(join(source, `theme/generated/theme-${scheme}.css`), "utf8"),
);
const componentSheets = readdirSync(join(import.meta.dirname, "components"))
  .filter((file) => file.endsWith(".css"))
  .map((file) => `components/${file}`);
const styles = [...componentSheets, "keyframes.css", "reset.css"]
  .map((file) => readFileSync(join(import.meta.dirname, file), "utf8"))
  .join("\n");

describe("native stylesheets", () => {
  test("every design token used by shared styles exists in both schemes", () => {
    const required = new Set([...styles.matchAll(/var\((--t-[\w-]+)/g)].map(([, name]) => name));
    required.delete("--t-zoom"); // Set by the current zoom preference.
    for (const scheme of theme) {
      const declared = new Set([...scheme.matchAll(/(--t-[\w-]+)\s*:/g)].map(([, name]) => name));
      expect([...required].filter((name) => !declared.has(name))).toEqual([]);
    }
  });

  test("the shared entry point imports every component stylesheet once", () => {
    const reset = readFileSync(join(import.meta.dirname, "reset.css"), "utf8");
    const imported = [...reset.matchAll(/@import "\.\/(components\/[^"]+)";/g)].map(
      ([, file]) => file,
    );
    expect(imported.toSorted()).toEqual(componentSheets.toSorted());
  });

  test("shared components use the global cascade and native CSS", () => {
    const files = readdirSync(source, { recursive: true, encoding: "utf8" });
    expect(files.filter((file) => file.endsWith(".module.css"))).toEqual([]);
    expect(styles).not.toMatch(/var\(--slatepencil-/);
  });
});

describe("component class selection", () => {
  test("uses the default variant until a defined value is supplied", () => {
    const classes = slotClasses(
      "widget",
      ["label", "icon"],
      {
        size: ["small", "large"],
        disabled: ["true"],
      },
      { size: "small" },
    );
    expect(classes({ size: undefined, disabled: false })).toEqual({
      label: "widget__label widget__label--size_small widget__label--disabled_false",
      icon: "widget__icon widget__icon--size_small widget__icon--disabled_false",
    });
    expect(classes({ size: "large", disabled: true }).icon).toBe(
      "widget__icon widget__icon--size_large widget__icon--disabled_true",
    );
  });

  test("compound classes apply only when every declared variant matches", () => {
    const classes = variantClasses(
      "slatepencil-surface",
      { raised: ["true"], outlined: ["true"] },
      {},
      [{ raised: true, outlined: true, className: "surface--compound" }],
    );
    expect(classes({ raised: true })).not.toContain("surface--compound");
    expect(classes({ raised: true, outlined: true })).toContain("slatepencil-surface--compound");
  });
});
