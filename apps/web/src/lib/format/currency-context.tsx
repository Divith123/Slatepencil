import { createContext, use, type ReactNode } from "react";

import { formatMoney } from "@/lib/domain/money";

const CurrencyContext = createContext("USD");

/** Tells everything below the currency the institution bills in, so an amount is written the same way everywhere. */
export function CurrencyProvider({
  currency,
  children,
}: {
  currency: string;
  children: ReactNode;
}) {
  return <CurrencyContext value={currency}>{children}</CurrencyContext>;
}

export const useCurrency = (): string => use(CurrencyContext);

/** An amount in minor units written in the institution's currency: `₹80.00`. */
export function useMoney(): (minor: number) => string {
  const currency = useCurrency();
  return (minor) => formatMoney(minor, currency);
}
