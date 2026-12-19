/**
 * Money crosses the API as whole minor units (cents, paise). These turn that into what a person
 * reads and types, using the number of decimals the currency really has: two for most, none for
 * the yen, three for the dinar. Both apps share this one arithmetic so a receipt, a table and a
 * spreadsheet row can never disagree about an amount.
 */

const exponents = new Map<string, number>();

// Built once: these run for every cell of a spreadsheet.
const SPACES_AND_COMMAS = /[\s,]/g;
const AMOUNT = /^(\d+)(?:\.(\d*))?$/;
const CURRENCY_SIGN = /^\p{Sc}+/u;
const CURRENCY_CODE = /^[A-Za-z]{3}(?=\d)/;

/** How many decimals the currency has. */
export function currencyExponent(currency: string): number {
  let exponent = exponents.get(currency);
  if (exponent === undefined) {
    try {
      exponent =
        new Intl.NumberFormat("en", { style: "currency", currency }).resolvedOptions()
          .maximumFractionDigits ?? 2;
    } catch {
      exponent = 2;
    }
    exponents.set(currency, exponent);
  }
  return exponent;
}

/** Rupee amounts are grouped the Indian way (1,00,000); every other currency the common way. */
const localeFor = (currency: string) => (currency === "INR" ? "en-IN" : "en-US");

const formatters = new Map<string, Intl.NumberFormat>();

/** One formatter per currency: building an `Intl.NumberFormat` is slow and tables call this per row. */
function formatterFor(currency: string, exponent: number): Intl.NumberFormat {
  let formatter = formatters.get(currency);
  if (!formatter) {
    formatter = new Intl.NumberFormat(localeFor(currency), {
      style: "currency",
      currency,
      minimumFractionDigits: exponent,
      maximumFractionDigits: exponent,
    });
    formatters.set(currency, formatter);
  }
  return formatter;
}

/** `150050` in USD as `$1,500.50`, with the decimals the currency really has. */
export function formatMoney(minor: number, currency: string): string {
  const exponent = currencyExponent(currency);
  try {
    return formatterFor(currency, exponent).format(minor / 10 ** exponent);
  } catch {
    return `${currency} ${(minor / 10 ** exponent).toFixed(exponent)}`;
  }
}

/** The sign people write before an amount: `$`, `₹`, `€`; the code itself when there is none. */
const symbols = new Map<string, string>();

export function currencySymbol(currency: string): string {
  let symbol = symbols.get(currency);
  if (symbol === undefined) {
    try {
      const parts = new Intl.NumberFormat(localeFor(currency), {
        style: "currency",
        currency,
        currencyDisplay: "narrowSymbol",
      }).formatToParts(0);
      symbol = parts.find((part) => part.type === "currency")?.value ?? currency;
    } catch {
      symbol = currency;
    }
    symbols.set(currency, symbol);
  }
  return symbol;
}

/** The amount as it is typed into a field: `150050` as `1500.5`, `150000` as `1500`. */
export function toInputValue(minor: number, currency: string): string {
  const exponent = currencyExponent(currency);
  const text = (minor / 10 ** exponent).toFixed(exponent);
  return exponent === 0 ? text : text.replace(/\.?0+$/, "");
}

/**
 * Reads what was typed into a field (`1500`, `1,500.50`, ` 1500.5 `) into minor units, or `null`
 * when it is not an amount: empty, negative, letters, or more decimals than the currency has.
 */
export function parseMoney(text: string, currency: string): number | null {
  const exponent = currencyExponent(currency);
  const clean = text.replace(SPACES_AND_COMMAS, "");
  const match = AMOUNT.exec(clean);
  if (!match) return null;
  const whole = match[1] as string;
  const fraction = match[2] ?? "";
  if (fraction.length > exponent) return null;
  const minor = Number(whole + fraction.padEnd(exponent, "0"));
  return Number.isSafeInteger(minor) ? minor : null;
}

/**
 * Reads an amount out of a spreadsheet row (`1500`, `1,500.50`, `₹ 1,00,000`, `INR 2000`) into
 * minor units. `undefined` when it is not an amount: letters, a minus sign, or more decimals than
 * the currency has. A spreadsheet's currency sign, spaces, thousands separators and three-letter
 * code are ignored, because exports write them whether the column header says so or not.
 */
export function parseMinorUnits(input: string, currency: string): number | undefined {
  const clean = input
    .replace(SPACES_AND_COMMAS, "")
    .replace(CURRENCY_SIGN, "")
    .replace(CURRENCY_CODE, "");
  return parseMoney(clean, currency) ?? undefined;
}

/** The number printed on a receipt: `R-0042`. */
export const receiptLabel = (number: number): string => `R-${String(number).padStart(4, "0")}`;

/** An amount held in minor units, in whole currency units: `150050` is `1500.5` in rupees. */
export const wholeUnits = (minor: number, currency: string): number =>
  minor / 10 ** currencyExponent(currency);
