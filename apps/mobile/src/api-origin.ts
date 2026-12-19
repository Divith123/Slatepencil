export function resolveApiOrigin(
  development: boolean,
  hostUri: string | undefined,
  configuredOrigin: string | undefined,
): string {
  if (development) {
    if (!hostUri)
      throw new Error("The Expo development server address is unavailable. Restart Expo.");
    return /^https?:\/\//.test(hostUri) ? hostUri.replace(/\/$/, "") : `http://${hostUri}`;
  }

  const origin = configuredOrigin?.trim();
  if (!origin || !/^https:\/\/[^/\s@?#]+\/?$/.test(origin)) {
    throw new Error("EXPO_PUBLIC_API_URL must be an HTTPS origin for a production build.");
  }
  return origin.replace(/\/$/, "");
}
