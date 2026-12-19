import {
  Link as RouterLink,
  notFound as routerNotFound,
  redirect as routerRedirect,
  useLocation,
  useRouter as useTanStackRouter,
} from "@tanstack/react-router";
import { useMemo, type AnchorHTMLAttributes } from "react";

import { clearReads } from "@/lib/api/read";

/** `/students?open=1#top` as the router wants it: a path, search values and a hash. */
function parseHref(href: string): {
  to: string;
  search: Record<string, string | string[]>;
  hash: string | undefined;
} {
  const url = new URL(href, "http://local");
  const search: Record<string, string | string[]> = {};
  for (const key of new Set(url.searchParams.keys())) {
    const all = url.searchParams.getAll(key);
    search[key] = all.length > 1 ? all : (all[0] ?? "");
  }
  return { to: url.pathname, search, hash: url.hash === "" ? undefined : url.hash.slice(1) };
}

const isExternal = (href: string): boolean => /^([a-z][a-z0-9+.-]*:|\/\/)/i.test(href);

export interface LinkProps extends Omit<AnchorHTMLAttributes<HTMLAnchorElement>, "href"> {
  href: string;
  replace?: boolean;
  prefetch?: boolean;
  scroll?: boolean;
}

/** A link that moves inside the app without loading the document again. */
export function Link({ href, replace, prefetch, scroll, ...rest }: LinkProps) {
  if (isExternal(href)) return <a href={href} {...rest} />;
  const { to, search, hash } = parseHref(href);
  return (
    <RouterLink
      to={to as never}
      search={search as never}
      hash={hash}
      replace={replace}
      resetScroll={scroll}
      preload={prefetch === false ? false : "intent"}
      {...rest}
    />
  );
}

export interface AppRouter {
  push: (href: string) => void;
  replace: (href: string) => void;
  back: () => void;
  forward: () => void;
  /** Loads the code and data of `href` ahead of a click. */
  prefetch: (href: string) => void;
  /** Reads the current screen's data again. */
  refresh: () => void;
}

export function useRouter(): AppRouter {
  const router = useTanStackRouter();
  return useMemo(
    () => ({
      push: (href) => void router.history.push(href),
      replace: (href) => void router.history.replace(href),
      back: () => router.history.back(),
      forward: () => router.history.forward(),
      prefetch: (href) => {
        void router.preloadRoute(parseHref(href) as never).catch(() => undefined);
      },
      refresh: () => {
        clearReads();
        void router.invalidate();
      },
    }),
    [router],
  );
}

export function usePathname(): string {
  return useLocation({ select: (location) => location.pathname });
}

export function useSearchParams(): URLSearchParams {
  const search = useLocation({ select: (location) => location.searchStr });
  return useMemo(() => new URLSearchParams(search), [search]);
}

/** Sends the visitor to `href`. Thrown from a route's `beforeLoad` or `loader`, it stops the load. */
export function redirect(href: string): never {
  const { to, search, hash } = parseHref(href);
  throw routerRedirect({ to: to as never, search: search as never, hash });
}

/** Ends the load with the not-found screen. */
export function notFound(): never {
  throw routerNotFound();
}
