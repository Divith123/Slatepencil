import {
  currencyExponent,
  currencySymbol,
  formatMoney,
  parseMinorUnits,
  parseMoney,
  receiptLabel,
  toInputValue,
  wholeUnits,
} from "../../../web/src/lib/domain/money/index.ts";
import { writeFixture } from "../lib/emit.ts";
import type { Rng } from "../lib/prng.ts";

const LEGACY = "packages/shared/src/money/money.ts";
const known = Intl.supportedValuesOf("currency");
const odd = ["INR", "inr", "usd", "ZZZ", "zzz", "us", "", "US$", "ABCD", "JP Y"];
const pickCurrency = (r: Rng): string =>
  r.chance(0.2)
    ? r.pick(odd)
    : r.chance(0.3)
      ? r.pick(["USD", "INR", "JPY", "KWD", "EUR"])
      : r.pick(known);

/** Whole minor units, skewed so that round numbers, zero, small and very large amounts all appear. */
function minor(r: Rng): number {
  const kind = r.int(0, 5);
  if (kind === 0) return 0;
  if (kind === 1) return r.int(-999, 999);
  if (kind === 2) return r.int(1, 99) * 100;
  if (kind === 3) return r.int(-10_000_000, 10_000_000);
  if (kind === 4) return r.int(-1_000_000_000_000, 1_000_000_000_000);
  return r.int(1, 9_999_999) * (r.chance(0.5) ? -1 : 1);
}

writeFixture(
  "money_exponent",
  LEGACY,
  (r) => ({ currency: pickCurrency(r) }),
  (i) => currencyExponent(i.currency),
);
writeFixture(
  "money_symbol",
  LEGACY,
  (r) => ({ currency: pickCurrency(r) }),
  (i) => currencySymbol(i.currency),
);
writeFixture(
  "money_format",
  LEGACY,
  (r) => ({ minor: minor(r), currency: pickCurrency(r) }),
  (i) => formatMoney(i.minor, i.currency),
);
writeFixture(
  "money_input_value",
  LEGACY,
  (r) => ({ minor: minor(r), currency: pickCurrency(r) }),
  (i) => toInputValue(i.minor, i.currency),
);
writeFixture(
  "money_whole_units",
  LEGACY,
  (r) => ({ minor: minor(r), currency: pickCurrency(r) }),
  (i) => wholeUnits(i.minor, i.currency),
);
writeFixture(
  "money_receipt_label",
  LEGACY,
  (r) => ({ number: r.chance(0.5) ? r.int(0, 99_999) : r.int(0, 9_007_199_254_740) }),
  (i) => receiptLabel(i.number),
);

const SIGNS = ["", "", "₹", "$", "€", "£", "¥", "₿", "US$", "-", "+", "abc", "INR", "usd ", "₹ "];
const SEPARATORS = ["", ",", " ", "\u00a0", "\ufeff", "\u0085", "\t", "\u202f"];
function amountText(r: Rng): string {
  const whole = String(r.int(0, 3) === 0 ? r.int(0, 99) : r.int(0, 100_000_000));
  const grouped = r.chance(0.4)
    ? whole.replace(/\B(?=(\d{3})+(?!\d))/g, r.pick(SEPARATORS))
    : whole;
  const fraction = r.chance(0.5)
    ? `.${"0123456789".slice(0, r.int(0, 4))}`
    : r.chance(0.1)
      ? "."
      : "";
  const noise = r.chance(0.08) ? r.pick(["x", "..", "1e5", "--", "٣", "１"]) : "";
  return `${r.pick(SIGNS)}${r.pick(SEPARATORS)}${grouped}${fraction}${noise}${r.pick(SEPARATORS)}`;
}
const huge = (r: Rng): string => (r.chance(0.05) ? "9".repeat(r.int(15, 40)) : amountText(r));

writeFixture(
  "money_parse",
  LEGACY,
  (r) => ({ text: huge(r), currency: pickCurrency(r) }),
  (i) => parseMoney(i.text, i.currency),
);
writeFixture(
  "money_parse_units",
  LEGACY,
  (r) => ({ text: huge(r), currency: pickCurrency(r) }),
  (i) => parseMinorUnits(i.text, i.currency) ?? null,
);
