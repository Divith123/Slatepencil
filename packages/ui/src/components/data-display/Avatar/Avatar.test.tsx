import { describe, expect, test } from "vitest";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { Avatar } from "./Avatar";
import { ThemeProvider, THEME_DARK } from "../../../theme";

const svgOf = (html: string) => html.match(/<svg[\s\S]*?<\/svg>/)?.[0];

function renderThemedAvatar(colorScheme: "light" | "dark", theme?: typeof THEME_DARK) {
  return svgOf(
    renderToStaticMarkup(
      <ThemeProvider colorScheme={colorScheme} theme={theme} applyToRoot={false}>
        <Avatar name="Alice" colorSeed="4" />
      </ThemeProvider>,
    ),
  );
}

describe("Boring Avatars faces", () => {
  test("keeps unresolved theme palettes identical during hydration while supporting resolved themes", () => {
    expect(renderThemedAvatar("light")).toBe(renderThemedAvatar("dark"));
    expect(renderThemedAvatar("dark", THEME_DARK)).not.toBe(renderThemedAvatar("dark"));
  });
  test("renders the package's Beam face for every identity without gradients or blur filters", () => {
    for (const name of ["Alice", "Bob", "Maria Mitchell", "Mia Chen", "Sunil", "Amelia"]) {
      const html = renderToStaticMarkup(createElement(Avatar, { name, shape: "circle" }));
      const svg = svgOf(html);
      expect(svg).toBeDefined();
      expect(svg).toContain('viewBox="0 0 36 36"');
      expect(svg).toContain("<path");
      expect(svg).not.toMatch(/linearGradient|radialGradient|<filter|display-p3|var\(/);
    }
  });
  test("uses an identity seed while leaving explicit icons intact", () => {
    const alice = svgOf(
      renderToStaticMarkup(createElement(Avatar, { name: "Alice", colorSeed: "record-1" })),
    );
    const renamed = svgOf(
      renderToStaticMarkup(createElement(Avatar, { name: "Alice Cooper", colorSeed: "record-1" })),
    );
    expect(alice).toBe(renamed);
    expect(renderToStaticMarkup(createElement(Avatar, { name: "Alice", icon: "A" }))).not.toContain(
      "<svg",
    );
  });
});
