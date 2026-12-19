import {
  getCitiesOfState,
  getCountryByCode,
  getCountryTimezones,
  getStatesOfCountry,
  type ICity,
  type IState,
} from "@countrystatecity/countries-browser";

/** Country summary as written to `/reference/countries.json`. */
export interface CountrySummary {
  iso2: string;
  name: string;
  native: string;
  currency: string;
  currencySymbol: string;
  dialCode: string;
}

export interface CurrencySummary {
  code: string;
  name: string;
  symbol: string;
}

const cache = new Map<string, Promise<unknown>>();

/** One load per key while it succeeds; a failed load is forgotten so the next call tries again. */
function memo<T>(key: string, load: () => Promise<T>): Promise<T> {
  const hit = cache.get(key);
  if (hit) return hit as Promise<T>;
  const pending = load();
  cache.set(key, pending);
  pending.catch(() => cache.delete(key));
  return pending;
}

async function readItems<T>(path: string): Promise<T[]> {
  const response = await fetch(path);
  if (!response.ok) throw new Error(`${path} answered ${response.status}`);
  const data = (await response.json()) as { items?: T[] };
  return data.items ?? [];
}

/**
 * Country, currency and dial-code catalogues come from the API. States, cities and time zones
 * come from the browser build of the same database. A list that could not be
 * loaded comes back empty, and is asked for again next time.
 */
export function listCountries(): Promise<CountrySummary[]> {
  return memo("countries", () => readItems<CountrySummary>("/reference/countries.json")).catch(
    () => [],
  );
}

export async function findCountry(countryCode: string): Promise<CountrySummary | undefined> {
  if (!countryCode) return undefined;
  const countries = await listCountries();
  return countries.find((entry) => entry.iso2 === countryCode);
}

/** ISO dial code, e.g. "+91". Empty when unknown. */
export async function countryDialCode(countryCode: string): Promise<string> {
  if (!countryCode) return "";
  return (await findCountry(countryCode))?.dialCode ?? "";
}

export function listCurrencies(): Promise<CurrencySummary[]> {
  return memo("currencies", () => readItems<CurrencySummary>("/reference/currencies.json")).catch(
    () => [],
  );
}

export function listStates(countryCode: string): Promise<IState[]> {
  if (!countryCode) return Promise.resolve([]);
  return memo(`states:${countryCode}`, () => getStatesOfCountry(countryCode));
}

export function listCities(countryCode: string, stateCode: string): Promise<ICity[]> {
  if (!countryCode || !stateCode) return Promise.resolve([]);
  return memo(`cities:${countryCode}:${stateCode}`, () => getCitiesOfState(countryCode, stateCode));
}

/** IANA zones the country officially uses. Empty when the dataset has none. */
export function countryTimezones(countryCode: string): Promise<string[]> {
  if (!countryCode) return Promise.resolve([]);
  return memo(`tz:${countryCode}`, async () => {
    try {
      return await getCountryTimezones(countryCode);
    } catch {
      const meta = await getCountryByCode(countryCode);
      return (meta?.timezones ?? []).map((zone) => zone.zoneName);
    }
  });
}

/** Country names in other languages and scripts, by ISO code; loaded only when a search needs them. */
function listTranslatedNames(): Promise<Record<string, string[]>> {
  return memo("translations", async () => {
    const response = await fetch("/reference/translations.json");
    if (!response.ok) throw new Error(`translations answered ${response.status}`);
    return (await response.json()) as Record<string, string[]>;
  });
}

/**
 * Countries matching a search term. Local matching runs first; only when
 * nothing matches are names written in other scripts read.
 */
export async function searchCountries(query: string): Promise<CountrySummary[]> {
  const countries = await listCountries();
  const term = query.trim().toLowerCase();
  if (term === "") return countries;

  const direct = countries.filter(
    (entry) =>
      entry.name.toLowerCase().includes(term) ||
      entry.native.toLowerCase().includes(term) ||
      entry.iso2.toLowerCase() === term,
  );
  if (direct.length > 0) return direct;

  try {
    const names = await listTranslatedNames();
    return countries.filter((entry) =>
      (names[entry.iso2] ?? []).some((name) => name.toLowerCase().includes(term)),
    );
  } catch {
    return [];
  }
}
