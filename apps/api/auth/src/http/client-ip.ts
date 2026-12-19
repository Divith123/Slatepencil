import { BlockList, isIP } from "node:net";

/** `::ffff:203.0.113.7` is the IPv4 address 203.0.113.7 as a dual-stack socket reports it. */
function normalise(address: string): string {
  return address.replace(/^::ffff:(\d+\.\d+\.\d+\.\d+)$/i, "$1");
}

const usable = (address: string | undefined): string | null =>
  address !== undefined && isIP(address) !== 0 ? address : null;

/**
 * Works out which address a request came from, the way Fastify's `trustProxy` list does: the socket's own address, unless that is one of the listed proxies, in which case
 * `X-Forwarded-For` is read from the right and the first address that is not a listed proxy wins.
 * With no list, a forwarded header is never believed, so a client cannot pick its own rate-limit
 * bucket. Returns null when no usable address is left.
 */
export function createClientIpResolver(
  trustedProxies: readonly string[],
): (peer: string | null, forwardedFor: string | null) => string | null {
  const proxies = new BlockList();
  for (const entry of trustedProxies) {
    const [address = "", prefix] = entry.split("/");
    const family = isIP(address) === 4 ? "ipv4" : "ipv6";
    if (prefix === undefined) proxies.addAddress(address, family);
    else proxies.addSubnet(address, Number(prefix), family);
  }
  const isProxy = (address: string): boolean => {
    const version = isIP(address);
    return version !== 0 && proxies.check(address, version === 4 ? "ipv4" : "ipv6");
  };

  return (peer, forwardedFor) => {
    if (peer === null) return null;
    const chain = [
      normalise(peer),
      ...(forwardedFor ?? "")
        .split(",")
        .map((entry) => normalise(entry.trim()))
        .filter(Boolean)
        .toReversed(),
    ];
    for (let index = 0; index < chain.length - 1; index++) {
      const address = chain[index];
      if (address === undefined || !isProxy(address)) return usable(address);
    }
    return usable(chain.at(-1));
  };
}

/**
 * Rewrites, in place, the headers better-auth is shown. It reads the client address from `x-forwarded-for` only, so
 * that header is always replaced by the resolved address (or removed), and the two others a client
 * could use to claim an address are dropped. Without this every rate limit would collapse into one
 * shared bucket, or be steerable by the caller.
 */
export function withClientIp(headers: Headers, ip: string | null): Headers {
  if (ip) headers.set("x-forwarded-for", ip);
  else headers.delete("x-forwarded-for");
  headers.delete("x-real-ip");
  headers.delete("forwarded");
  return headers;
}
