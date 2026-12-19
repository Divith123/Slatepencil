import { useCallback, useEffect, useRef, useState } from "react";

import { AuthField } from "../../../_auth/_components/fields/auth-field";
import { Entrance } from "../../../_components/layout/entrance";
import type { Choice } from "../../_lib/institution/options";
import {
  listCities,
  listCountries,
  listStates,
  searchCountries,
  findCountry,
} from "../../_lib/location/geo";
import type { ErrorMap } from "../../_lib/institution/validation";
import type { LocationForm } from "../../_lib/location/location-form";
import { ChoiceSelect } from "../shared/fields/choice-select";
import { StepActions } from "../shared/step/step-actions";
import { StepLayout } from "../shared/step/step-layout";
import { Input, Text } from "@repo/ui";
import { lookupPostal } from "../../_lib/location/postal";

interface StepLocationProps {
  location: LocationForm;
  onChange: (patch: Partial<LocationForm>) => void;
  /** Called when the country changes so dependent defaults can follow. */
  onCountryChange: (countryCode: string) => void;
  errors: ErrorMap;
  onContinue: () => void;
}

export function StepLocation({
  location,
  onChange,
  onCountryChange,
  errors,
  onContinue,
}: StepLocationProps) {
  const [states, setStates] = useState<Choice[]>([]);
  const [countries, setCountries] = useState<Choice[]>([]);
  const [cities, setCities] = useState<Choice[]>([]);
  const [postalChecking, setPostalChecking] = useState(false);
  const [postalNote, setPostalNote] = useState("");
  // Only the latest lookup may answer: a slower earlier one is cancelled.
  const postalRequest = useRef<AbortController | null>(null);
  useEffect(() => () => postalRequest.current?.abort(), []);

  useEffect(() => {
    let cancelled = false;
    listCountries()
      .then((list) => {
        if (!cancelled)
          setCountries(list.map((entry) => ({ value: entry.iso2, label: entry.name })));
      })
      .catch(() => {
        if (!cancelled) setCountries([]);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const loadCountries = useCallback(async (query: string) => {
    const list = await searchCountries(query);
    return list.map((entry) => ({
      value: entry.iso2,
      label: entry.name,
      search: `${entry.name} ${entry.native}`,
    }));
  }, []);

  // Country drives the state list. Resetting what depends on it happens in the country handler, so
  // returning to this step with saved answers keeps them.
  useEffect(() => {
    let cancelled = false;
    setStates([]);
    if (!location.countryCode) return;
    listStates(location.countryCode)
      .then((list) => {
        if (cancelled) return;
        setStates(list.map((entry) => ({ value: entry.iso2, label: entry.name })));
      })
      .catch(() => {
        if (!cancelled) setStates([]);
      });

    return () => {
      cancelled = true;
    };
  }, [location.countryCode]);

  useEffect(() => {
    if (!location.countryCode || !location.stateCode) {
      setCities([]);
      return;
    }
    let cancelled = false;
    listCities(location.countryCode, location.stateCode)
      .then((list) => {
        if (!cancelled)
          setCities(list.map((entry) => ({ value: String(entry.id), label: entry.name })));
      })
      .catch(() => {
        if (!cancelled) setCities([]);
      });
    return () => {
      cancelled = true;
    };
  }, [location.countryCode, location.stateCode]);

  // Reconcile loaded state list with any state pre-filled from postal record
  useEffect(() => {
    if (states.length === 0 || !location.state) return;
    const match = states.find(
      (entry) =>
        entry.label.toLowerCase() === location.state.trim().toLowerCase() ||
        entry.value.toLowerCase() === location.stateCode.trim().toLowerCase(),
    );
    if (match && location.stateCode !== match.value) {
      onChange({ stateCode: match.value, state: match.label });
    }
  }, [states, location.state, location.stateCode, onChange]);

  // Reconcile loaded city list with any city pre-filled from postal record
  useEffect(() => {
    if (cities.length === 0 || !location.city) return;
    const match = cities.find(
      (entry) =>
        entry.label.toLowerCase() === location.city.trim().toLowerCase() ||
        entry.value === location.cityId,
    );
    if (match && (location.cityId !== match.value || location.city !== match.label)) {
      onChange({ cityId: match.value, city: match.label });
    }
  }, [cities, location.city, location.cityId, onChange]);

  async function checkPostal(code: string) {
    postalRequest.current?.abort();
    const value = code.trim();
    if (value === "" || !location.countryCode) {
      setPostalChecking(false);
      setPostalNote("");
      onChange({ postalExists: null });
      return;
    }

    const request = new AbortController();
    postalRequest.current = request;
    setPostalChecking(true);
    try {
      const data = await lookupPostal(location.countryCode, value);
      if (request.signal.aborted) return;

      if (data.supported !== true) {
        // No postal data for this country: say nothing rather than invent a rule.
        setPostalChecking(false);
        setPostalNote("");
        onChange({ postalExists: null });
        return;
      }

      if (data.match === "none") {
        setPostalChecking(false);
        setPostalNote(`That postal code does not exist in ${location.country}.`);
        onChange({ postalExists: false });
        return;
      }

      // An area match shows the area is real; the code itself stays unchecked.
      const filled: Partial<LocationForm> = { postalExists: data.match === "exact" ? true : null };
      const added: string[] = [];

      if (data.stateName && data.stateCode && location.state.trim() === "") {
        filled.state = data.stateName;
        filled.stateCode = data.stateCode;
        added.push(data.stateName);
      }
      const postalCity = data.city?.trim();
      if (postalCity && location.city.trim() === "") {
        const matchingCity = cities.find(
          (entry) => entry.label.toLowerCase() === postalCity.toLowerCase(),
        );
        filled.city = matchingCity ? matchingCity.label : postalCity;
        filled.cityId = matchingCity ? matchingCity.value : "";
        added.push(filled.city);
      }
      const countryName = (await findCountry(location.countryCode))?.name ?? location.country;
      if (location.country.trim() === "" && countryName) filled.country = countryName;

      onChange(filled);
      setPostalChecking(false);
      const place = countryName;
      setPostalNote(
        added.length > 0
          ? `Filled in from the postal record: ${added.join(", ")}.`
          : data.match === "exact"
            ? `Postcode found in ${place}.`
            : `That postal area is in ${place}. The full code could not be checked.`,
      );
    } catch {
      if (request.signal.aborted) return;
      // A network failure is not the same as an invalid code.
      setPostalChecking(false);
      setPostalNote("We could not check that postal code. Enter the details yourself.");
      onChange({ postalExists: null });
    }
  }

  const displayedNote = postalChecking ? "Checking that postal code..." : postalNote;

  return (
    <StepLayout
      title="Where are you based?"
      subtitle="This sets your currency and time zone."
      footer={<StepActions onContinue={onContinue} errors={errors} />}
    >
      <div
        className={
          "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4 sm:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
        }
      >
        <ChoiceSelect
          id="country"
          label="Country"
          value={location.countryCode}
          onChange={(code) => {
            if (code === location.countryCode) return;
            const country = countries.find((entry) => entry.value === code)?.label ?? "";
            postalRequest.current?.abort();
            setPostalChecking(false);
            setPostalNote("");
            // Country drives state, city, currency and time zone, so everything resets with it.
            onChange({
              countryCode: code,
              country,
              stateCode: "",
              state: "",
              cityId: "",
              city: "",
              postalExists: null,
            });
            onCountryChange(code);
          }}
          loadOptions={loadCountries}
          placeholder="Select a country"
          errors={errors}
        />

        <AuthField id="pin-code" label="Postal code" error={errors.pinCode}>
          <Input
            id="pin-code"
            value={location.pinCode}
            onValueChange={(value) => onChange({ pinCode: value })}
            onBlur={(event) => void checkPostal(event.target.value)}
            placeholder="Enter your postal code"
            aria-invalid={errors.pinCode ? true : undefined}
            aria-describedby={errors.pinCode ? "pin-code-error" : "pin-code-note"}
          />
          {displayedNote ? (
            <Text
              size="sm"
              color="secondary"
              render={<span />}
              id="pin-code-note"
              aria-live="polite"
            >
              {displayedNote}
            </Text>
          ) : null}
        </AuthField>

        {location.countryCode ? (
          <Entrance trigger={Boolean(location.countryCode)}>
            <ChoiceSelect
              id="state"
              label="State / Province"
              value={location.stateCode || location.state}
              onChange={(code) => {
                const match = states.find((entry) => entry.value === code);
                onChange({
                  stateCode: code,
                  state: match?.label ?? code,
                  cityId: "",
                  city: "",
                });
              }}
              options={states}
              selectedLabel={location.state}
              placeholder={states.length > 0 ? "Select a state" : "This country has no states"}
              errors={errors}
            />
          </Entrance>
        ) : null}

        {location.stateCode ? (
          <Entrance trigger={Boolean(location.stateCode)}>
            <ChoiceSelect
              id="city"
              label="City"
              value={location.cityId || location.city}
              onChange={(code) => {
                const match = cities.find((entry) => entry.value === code);
                onChange({
                  cityId: code,
                  city: match?.label ?? code,
                });
              }}
              options={cities}
              selectedLabel={location.city}
              placeholder={cities.length > 0 ? "Select a city" : "This state has no cities"}
              errors={errors}
            />
          </Entrance>
        ) : null}

        <div className={"sm:slatepencil-grid-c_span_2_/_span_2"}>
          <AuthField id="address" label="Street address" error={errors.address}>
            <Input
              id="address"
              value={location.address}
              onValueChange={(value) => onChange({ address: value })}
              placeholder="e.g. 12 Harbour Road"
              aria-invalid={errors.address ? true : undefined}
              aria-describedby={errors.address ? "address-error" : undefined}
            />
          </AuthField>
        </div>
      </div>
    </StepLayout>
  );
}
