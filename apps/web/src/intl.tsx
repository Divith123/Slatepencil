import { intlConfig } from "@repo/i18n";
import { IntlProvider } from "react-intl";
import type { ReactNode } from "react";

export function AppIntlProvider({ children }: { children: ReactNode }) {
  const preferences = typeof navigator === "undefined" ? [] : navigator.languages;
  return <IntlProvider {...intlConfig(preferences)}>{children}</IntlProvider>;
}
