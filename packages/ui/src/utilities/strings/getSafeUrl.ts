const SAFE_URL_PROTOCOLS = new Set(["http:", "https:", "mailto:", "tel:"]);

const SAME_ORIGIN_PROBE_BASE_URL = "https://same-origin-probe.invalid";

/** `ftp://…`, `ssh://…`: an address that names its own scheme, as opposed to `example.com:8080`. */
const EXPLICIT_SCHEME = /^[a-z][a-z0-9+.-]*:\/\//i;

const isSafeUrl = (url: string): boolean => {
  if (url.startsWith("/")) {
    try {
      return new URL(url, SAME_ORIGIN_PROBE_BASE_URL).origin === SAME_ORIGIN_PROBE_BASE_URL;
    } catch {
      return false;
    }
  }

  try {
    const parsed = new URL(url);

    return SAFE_URL_PROTOCOLS.has(parsed.protocol);
  } catch {
    return false;
  }
};

export const getSafeUrl = (url: string | undefined | null): string | undefined => {
  if (!url || url.trim().length === 0) {
    return undefined;
  }

  if (isSafeUrl(url)) {
    return url;
  }

  if (url.startsWith("/") || EXPLICIT_SCHEME.test(url)) {
    return undefined;
  }

  const withScheme = `https://${url}`;

  return isSafeUrl(withScheme) ? withScheme : undefined;
};
