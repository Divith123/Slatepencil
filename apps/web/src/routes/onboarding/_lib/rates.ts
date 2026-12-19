export type RateBook = Record<string, number> | null;

let pending: Promise<RateBook> | null = null;

/** Published USD table, fetched once per session. Null means no rate was available. */
export function loadRates(): Promise<RateBook> {
  pending ??= fetch("/v1/reference/rates")
    .then(async (response) => {
      if (!response.ok) return null;
      const payload = (await response.json()) as { rates?: Record<string, unknown> };
      const rates: Record<string, number> = {};
      for (const [code, value] of Object.entries(payload.rates ?? {})) {
        if (typeof value === "number" && Number.isFinite(value) && value > 0) rates[code] = value;
      }
      return Object.keys(rates).length > 0 ? rates : null;
    })
    .catch(() => null);
  return pending;
}

function isConverted(currency: string, rates: RateBook): boolean {
  return currency !== "" && currency !== "USD" && rates?.[currency] != null;
}

/** Without a rate for that currency the figure stays in USD, which is what the price is. */
export function planPrice(usd: number, currency: string, rates: RateBook): string {
  const code = currency || "USD";
  const converted = isConverted(currency, rates);
  const amount = converted ? usd * (rates?.[code] ?? 1) : usd;
  const display = converted ? code : "USD";
  try {
    return new Intl.NumberFormat(undefined, { style: "currency", currency: display }).format(
      amount,
    );
  } catch {
    return `${amount.toFixed(2)} ${display}`;
  }
}
