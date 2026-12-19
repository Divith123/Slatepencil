import { intlConfig } from "@repo/i18n";
import { IntlProvider } from "react-intl";
import { useLocales } from "expo-localization";
import type { ReactNode } from "react";

export function AppIntlProvider({ children }: { children: ReactNode }) {
  const preferences = useLocales().map(({ languageTag }) => languageTag);
  return <IntlProvider {...intlConfig(preferences)}>{children}</IntlProvider>;
}
