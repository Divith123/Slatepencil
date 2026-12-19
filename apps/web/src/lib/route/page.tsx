import { Outlet, useMatch } from "@tanstack/react-router";
import type { ReactNode } from "react";

type Search = Record<string, string | string[] | undefined>;

/** Search values as the router hands them over: plain text, or a list when a key repeats. */
export function anySearch(raw: Record<string, unknown>): Search {
  const search: Search = {};
  for (const [key, value] of Object.entries(raw)) {
    if (typeof value === "string") search[key] = value;
    else if (Array.isArray(value)) search[key] = value.map(String);
    else if (typeof value === "number" || typeof value === "boolean") search[key] = String(value);
  }
  return search;
}

interface Loaded {
  params?: Record<string, string>;
  search?: Search;
}

/**
 * Runs a screen's async body in the route's `loader`: the awaits, the permission checks and the
 * `redirect()` / `notFound()` calls happen before anything is shown, and what the body returns is
 * what the route draws (see `PageOutput`). The body receives `params` and `searchParams` as it was
 * written to, so a screen keeps its order of checks exactly.
 */
export function loadPage<Props extends object>(
  page: (props: Props) => ReactNode | void | Promise<ReactNode | void>,
  { params = {}, search = {} }: Loaded = {},
): Promise<ReactNode> {
  const props = { params: Promise.resolve(params), searchParams: Promise.resolve(search) };
  return Promise.resolve(page(props as unknown as Props)).then((drawn) => drawn ?? null);
}

/** The same for a layout: its `children` are the router's outlet. */
export function loadLayout<Props extends object>(
  layout: (props: Props) => ReactNode | void | Promise<ReactNode | void>,
  { params = {} }: Loaded = {},
): Promise<ReactNode> {
  const props = { params: Promise.resolve(params), children: <Outlet /> };
  return Promise.resolve(layout(props as unknown as Props)).then((drawn) => drawn ?? null);
}

/** Draws what the route's loader produced. */
export function PageOutput(): ReactNode {
  return useMatch({ strict: false, select: (match) => match.loaderData as ReactNode });
}
