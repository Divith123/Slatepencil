// Refresh the public reference snapshot embedded by the Rust API.
import { writeFile } from "node:fs/promises";
import { gzipSync } from "node:zlib";

import { getCountries } from "@countrystatecity/countries";
import { getCurrencies } from "@countrystatecity/currencies";
import { getPhonecodes } from "@countrystatecity/phonecodes";
import {
  getAllPostalCodesOfCountry,
  getSupportedCountryCodes,
} from "@countrystatecity/postalcodes";
import { getTranslations } from "@countrystatecity/translations";

const output = new URL("../services/api/src/reference/data/", import.meta.url);
const index = {};
const chunks = [];
let offset = 0;

function append(name, value) {
  const bytes = gzipSync(JSON.stringify(value));
  index[name] = [offset, bytes.length];
  chunks.push(bytes);
  offset += bytes.length;
}

const [countries, phonecodes, currencies, translations] = await Promise.all([
  getCountries(),
  getPhonecodes(),
  getCurrencies(),
  getTranslations(),
]);
const dialByCode = new Map(phonecodes.map((entry) => [entry.iso2, entry.dialCode]));
append("countries.json", {
  items: countries.map((entry) => ({
    iso2: entry.iso2,
    name: entry.name,
    native: entry.native,
    currency: entry.currency,
    currencySymbol: entry.currency_symbol,
    dialCode: dialByCode.get(entry.iso2) ?? (entry.phonecode ? `+${entry.phonecode}` : ""),
  })),
});
append("currencies.json", {
  items: currencies.map((entry) => ({ code: entry.code, name: entry.name, symbol: entry.symbol })),
});
append(
  "translations.json",
  Object.fromEntries(
    translations.map((entry) => [
      entry.iso2,
      [...new Set(Object.values(entry.translations ?? {}))],
    ]),
  ),
);

let files = 0;
for (const country of (await getSupportedCountryCodes()).toSorted()) {
  const records = await getAllPostalCodesOfCountry(country);
  /* [code, state code, locality]: all the lookup reads. */
  append(
    `postal/${country}.json`,
    records.map((record) => [record.code, record.state_code, record.locality_name]),
  );
  files += 1;
}
await writeFile(new URL("reference.pack", output), Buffer.concat(chunks));
const entries = Object.entries(index).map(
  ([name, [start, size]]) => `  ${JSON.stringify(name)}: [${start}, ${size}]`,
);
await writeFile(new URL("index.json", output), `{\n${entries.join(",\n")}\n}\n`);
console.log(`Embedded ${files} postal files and three reference catalogues.`);
