export const SOURCE_LOCALE = "en-IN";

/** The first supported BCP 47 preference, independent of message availability. */
export function resolveLocale(preferred: readonly string[]): string {
  for (const candidate of preferred) {
    try {
      const [locale] = Intl.DateTimeFormat.supportedLocalesOf(candidate, {
        localeMatcher: "lookup",
      });
      if (locale) return locale;
    } catch (error) {
      // Invalid tags from a host or persisted preference must not hide the next preference.
      if (!(error instanceof RangeError)) throw error;
    }
  }
  return SOURCE_LOCALE;
}
