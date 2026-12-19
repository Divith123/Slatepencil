import { resolveLocale, SOURCE_LOCALE } from "./locale";
import english from "./locales/en.json";

const catalogs: ReadonlyMap<string, Record<string, string>> = new Map([["en", english]]);

export function intlConfig(preferences: readonly string[]) {
  const locale = resolveLocale(preferences);
  const [language] = locale.split("-");
  const messages = catalogs.get(locale) ?? (language ? catalogs.get(language) : undefined);
  return { locale, defaultLocale: SOURCE_LOCALE, messages };
}
