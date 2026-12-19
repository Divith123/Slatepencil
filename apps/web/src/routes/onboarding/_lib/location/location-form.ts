export interface LocationForm {
  /** ISO 3166-1 alpha-2. Empty until a country is chosen. */
  countryCode: string;
  country: string;
  stateCode: string;
  state: string;
  cityId: string;
  city: string;
  pinCode: string;
  /**
   * null: no postal system for this country, or not checked yet.
   * true / false: the code does or does not exist in the real dataset.
   */
  postalExists: boolean | null;
  address: string;
}
