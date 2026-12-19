import { describe, expect, test } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";

import { VerifiedBadge } from "./VerifiedBadge";

const render = (props: Parameters<typeof VerifiedBadge>[0] = {}) =>
  renderToStaticMarkup(<VerifiedBadge {...props} />);

const fills = (html: string) => [...html.matchAll(/<path[^>]*? fill="([^"]+)"/g)].map((m) => m[1]);

describe("VerifiedBadge", () => {
  test("is an image named Verified unless a label says more", () => {
    expect(render()).toContain('role="img"');
    expect(render()).toContain('aria-label="Verified"');
    expect(render({ label: "Verified school" })).toContain('aria-label="Verified school"');
  });

  test("paints the seal and the check in each flat colourway of the artwork", () => {
    expect(fills(render({ variant: "default" }))).toEqual(["#0085FF", "#FFFFFF"]);
    expect(fills(render({ variant: "light" }))).toEqual(["#FFFFFF", "#0085FF"]);
    expect(fills(render({ variant: "dark" }))).toEqual(["#26272D", "#0085FF"]);
  });

  test("paints the gold seal with the gradient and the check black", () => {
    const html = render({ variant: "gold" });
    const id = /<linearGradient id="([^"]+)"/.exec(html)?.[1];
    expect(id).toBeDefined();
    expect(fills(html)).toEqual([`url(#${id})`, "#000000"]);
    expect(html.match(/<stop /g)).toHaveLength(6);
    expect(render({ variant: "default" })).not.toContain("linearGradient");
  });

  test("cuts the check out of the seal with the even-odd rule", () => {
    expect(render()).toContain('fill-rule="evenodd"');
  });

  test("reports its size and colourway as data attributes for the recipe", () => {
    const html = render({ size: "xl", variant: "dark" });
    expect(html).toContain('data-size="xl"');
    expect(html).toContain('data-variant="dark"');
  });
});
