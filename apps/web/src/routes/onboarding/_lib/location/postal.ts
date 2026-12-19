/* Postal-code lookup over the per-country reference data served by the API at
   /reference/postal/<ISO2>.json. Matching ignores case, spaces and hyphens. Some countries are
   listed only by area (outward codes, sorting districts, five-digit ZIPs), so a code written in two
   parts, `K1A 0B1` or `10001-1234`, falls back to the longest listed code its first part starts
   with. A code written as one run of characters never does: `5600011` is a mistyped `560001`, not
   a place inside it. Nothing here knows any one country's format. */

import { getStatesOfCountry } from "@countrystatecity/countries-browser";

/** [code, state code, locality name] */
type PostalRow = [string, string | null, string | null];

export interface PostalAnswer {
  supported: boolean;
  /** `exact`: the code is listed. `area`: only its area is, so the code itself is unchecked. */
  match?: "exact" | "area" | "none";
  countryCode?: string;
  stateCode?: string | null;
  stateName?: string | null;
  city?: string | null;
}

interface CountryIndex {
  byCode: Map<string, PostalRow[]>;
  /** Distinct lengths of the compact codes, longest first. */
  lengths: number[];
}

/** Longer than any postal code in use; anything past it is refused before a file is read. */
const POSTAL_CODE_MAX = 12;
const POSTAL_CODE_SHAPE = /^[A-Za-z0-9][A-Za-z0-9 -]*$/;
/** Countries kept indexed at once. */
const INDEXED_COUNTRIES = 8;

const compact = (code: string): string => code.toUpperCase().replace(/[\s-]+/g, "");

const isPostalCodeShape = (code: string): boolean =>
  code.length <= POSTAL_CODE_MAX && POSTAL_CODE_SHAPE.test(code);

const indexes = new Map<string, Promise<CountryIndex | null>>();

async function build(country: string): Promise<CountryIndex | null> {
  const response = await fetch(`/reference/postal/${country}.json`);
  if (response.status === 404) return null;
  if (!response.ok) throw new Error(`postal ${country} answered ${response.status}`);
  const byCode = new Map<string, PostalRow[]>();
  for (const row of (await response.json()) as PostalRow[]) {
    const key = compact(row[0]);
    const same = byCode.get(key);
    if (same) same.push(row);
    else byCode.set(key, [row]);
  }
  const lengths = [...new Set([...byCode.keys()].map((key) => key.length))].toSorted(
    (a, b) => b - a,
  );
  return { byCode, lengths };
}

function indexOf(country: string): Promise<CountryIndex | null> {
  const known = indexes.get(country);
  if (known) {
    indexes.delete(country);
    indexes.set(country, known);
    return known;
  }
  const pending = build(country);
  indexes.set(country, pending);
  pending.catch(() => indexes.delete(country));
  while (indexes.size > INDEXED_COUNTRIES) {
    const oldest = indexes.keys().next().value;
    if (oldest === undefined) break;
    indexes.delete(oldest);
  }
  return pending;
}

type Found =
  | { kind: "unsupported" }
  | { kind: "none" }
  | { kind: "exact"; rows: PostalRow[] }
  | { kind: "area"; rows: PostalRow[] };

async function matchPostalCode(countryCode: string, code: string): Promise<Found> {
  const index = await indexOf(countryCode.toUpperCase());
  if (!index) return { kind: "unsupported" };
  const exact = index.byCode.get(compact(code));
  if (exact) return { kind: "exact", rows: exact };

  const [outward, ...rest] = code.trim().split(/[\s-]+/);
  if (!outward || rest.length === 0) return { kind: "none" };
  const head = compact(outward);
  for (const length of index.lengths) {
    if (length > head.length) continue;
    const area = index.byCode.get(head.slice(0, length));
    if (area) return { kind: "area", rows: area };
  }
  return { kind: "none" };
}

/** What the dataset says about a postal code in a country. */
export async function lookupPostal(countryCode: string, code: string): Promise<PostalAnswer> {
  const country = countryCode.trim().toUpperCase();
  const value = code.trim();
  if (!/^[A-Z]{2}$/.test(country) || !isPostalCodeShape(value)) {
    return { supported: true, match: "none" };
  }
  const found = await matchPostalCode(country, value);
  if (found.kind === "unsupported") return { supported: false };
  if (found.kind === "none") return { supported: true, match: "none", countryCode: country };

  const row = found.rows.find((entry) => entry[1]) ?? found.rows[0];
  const stateCode = row?.[1] ?? null;
  const states = stateCode ? await getStatesOfCountry(country) : [];
  const state = states.find((entry) => entry.iso2 === stateCode) ?? null;
  return {
    supported: true,
    match: found.kind,
    countryCode: country,
    stateCode: state ? stateCode : null,
    stateName: state?.name ?? null,
    // An area's locality names the area, not the place the code belongs to.
    city: found.kind === "exact" ? (row?.[2] ?? null) : null,
  };
}
