import { useEffect, useState, type ReactNode } from "react";

import { Entrance } from "../../../_components/layout/entrance";
import { OptionSelect } from "../../../_components/forms/fields/option-select";
import { getTimezones } from "@countrystatecity/timezones";
import { countryTimezones, findCountry, listCurrencies } from "../../_lib/location/geo";
import {
  DATE_FORMATS,
  LANGUAGES,
  SATURDAY_RULES,
  WEEK_DAYS,
  type Choice,
} from "../../_lib/institution/options";
import type { ErrorMap } from "../../_lib/institution/validation";
import type { ConfigurationForm } from "../types";
import { StepActions } from "../shared/step/step-actions";
import { StepLayout } from "../shared/step/step-layout";
import { Checkbox, Form, SearchableSelect, Text, TimePicker } from "@repo/ui";

const DAY_OPTIONS = WEEK_DAYS.map((day) => ({ label: day.label, value: day.id }));

const STRING_FIELDS = [
  "language",
  "timezone",
  "dateFormat",
  "currency",
  "startTime",
  "endTime",
] as const;

/** Static choices as a compound select; the form injects value/onValueChange. */
function StaticChoice({
  value,
  onValueChange,
  id,
  options,
  placeholder,
}: {
  value?: unknown;
  onValueChange?: (next: unknown) => void;
  id?: string;
  options: Choice[];
  placeholder: string;
}) {
  return (
    <OptionSelect
      id={id}
      size="md"
      value={typeof value === "string" ? value : ""}
      options={options}
      placeholder={placeholder}
      popupProps={{ side: "bottom", sideOffset: 8 }}
      onChange={(next) => onValueChange?.(next ?? "")}
    />
  );
}

/** Long lists as a dropdown with a search box; the form injects value/onValueChange. */
function SearchableChoice({
  value,
  onValueChange,
  id,
  options,
  placeholder,
}: {
  value?: unknown;
  onValueChange?: (next: unknown) => void;
  id?: string;
  options: Choice[];
  placeholder: string;
}) {
  return (
    <SearchableSelect
      id={id}
      placeholder={placeholder}
      options={options}
      value={typeof value === "string" ? value : ""}
      onValueChange={(next) => onValueChange?.(next)}
    />
  );
}

type ChoiceKey = "language" | "currency" | "dateFormat" | "timezone";

interface StepConfigurationProps {
  countryCode: string;
  configuration: ConfigurationForm;
  onChange: (patch: Partial<ConfigurationForm>) => void;
  errors: ErrorMap;
  onContinue: () => void;
}

export function StepConfiguration({
  countryCode,
  configuration,
  onChange,
  errors,
  onContinue,
}: StepConfigurationProps) {
  const [form] = Form.useForm<ConfigurationForm>();
  const [currencyOptions, setCurrencyOptions] = useState<Choice[]>([]);
  const [timezoneOptions, setTimezoneOptions] = useState<Choice[]>([]);

  useEffect(() => {
    let cancelled = false;
    listCurrencies()
      .then((list) => {
        if (cancelled) return;
        setCurrencyOptions(
          list.map((entry) => ({
            value: entry.code,
            label: `${entry.code} \u00b7 ${entry.symbol} \u00b7 ${entry.name}`,
            search: `${entry.code} ${entry.name} ${entry.symbol}`,
          })),
        );
      })
      .catch(() => undefined);
    getTimezones()
      .then((list) => {
        if (cancelled) return;
        const unique = Array.from(new Map(list.map((zone) => [zone.zoneName, zone])).values());
        setTimezoneOptions(
          unique.map((zone) => ({
            value: zone.zoneName,
            label: `${zone.zoneName} (${zone.abbreviation})`,
            search: `${zone.zoneName} ${zone.abbreviation}`,
          })),
        );
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, []);

  // A zone the dataset doesn't recognise is a legacy alias; re-pick from the country.
  useEffect(() => {
    let cancelled = false;
    getTimezones()
      .then((zones) => {
        if (cancelled || zones.some((zone) => zone.zoneName === configuration.timezone)) return;
        return countryTimezones(countryCode).then((countryZones) => {
          const fallback = countryZones[0];
          if (cancelled || !fallback || fallback === configuration.timezone) return;
          form.setFieldsValue({ timezone: fallback });
          onChange({ timezone: fallback });
        });
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [configuration.timezone, countryCode, form, onChange]);

  // An older save may hold no currency even though the country is known.
  useEffect(() => {
    if (configuration.currency !== "" || countryCode === "") return;
    let cancelled = false;
    findCountry(countryCode).then((country) => {
      if (cancelled || !country?.currency) return;
      form.setFieldsValue({ currency: country.currency });
      onChange({ currency: country.currency });
    });
    return () => {
      cancelled = true;
    };
  }, [configuration.currency, countryCode, form, onChange]);

  // Pickers can report null after clearing; the step keeps plain strings.
  function handleValuesChange(changed: Partial<ConfigurationForm>) {
    const next: Record<string, unknown> = { ...changed };
    // Only keys present in the emission may be coerced; inserting missing ones
    // would wipe sibling fields the parent still holds (single-key emissions).
    for (const field of STRING_FIELDS) {
      if (Object.hasOwn(next, field) && (next[field] === null || next[field] === undefined)) {
        next[field] = "";
      }
    }
    if (
      Object.hasOwn(next, "saturdayOff") &&
      (next.saturdayOff === null || next.saturdayOff === undefined)
    ) {
      next.saturdayOff = "none";
    }
    if (
      Object.hasOwn(next, "workingWeek") &&
      (next.workingWeek === null || next.workingWeek === undefined)
    ) {
      next.workingWeek = [];
    }
    onChange(next as Partial<ConfigurationForm>);
  }

  function errorProps(key: string) {
    const error = errors[key];
    return {
      validateStatus: error ? ("error" as const) : undefined,
      help: error ? (
        <Text
          color="danger"
          render={<span />}

          id={`${key}-error`}
          role="alert"
        >
          {error}
        </Text>
      ) : undefined,
    };
  }

  function choiceField(
    key: ChoiceKey,
    label: string,
    placeholder: string,
    options: Choice[],
    extra?: ReactNode,
    searchable?: boolean,
  ) {
    return (
      <Form.Item
        field={key}
        data-field={key}
        label={label}
        required
        extra={extra}
        {...errorProps(key)}
      >
        {searchable ? (
          <SearchableChoice id={key} options={options} placeholder={placeholder} />
        ) : (
          <StaticChoice id={key} options={options} placeholder={placeholder} />
        )}
      </Form.Item>
    );
  }

  return (
    <StepLayout
      title="Set your defaults"
      subtitle="Language, calendar and hours."
      footer={<StepActions onContinue={onContinue} errors={errors} />}
    >
      <Form
        form={form}
        layout="vertical"
        requiredSymbol={{ position: "end" }}
        initialValues={configuration}
        onValuesChange={handleValuesChange}
        noValidate
      >
        <section>
          <div
            className={
              "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4 sm:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
            }
          >
            <div>
              {choiceField(
                "language",
                "Default language",
                "Choose a language",
                LANGUAGES,
                undefined,
                true,
              )}
            </div>
            <div>
              {choiceField(
                "currency",
                "Currency",
                "Choose a currency",
                currencyOptions,
                undefined,
                true,
              )}
            </div>
            <div>
              {choiceField("dateFormat", "Date format", "Choose a date format", DATE_FORMATS)}
            </div>
            <div>
              {choiceField(
                "timezone",
                "Time zone",
                "Choose a time zone",
                timezoneOptions,
                undefined,
                true,
              )}
            </div>
          </div>
        </section>

        <section>
          <Form.Item
            field="workingWeek"
            data-field="workingWeek"
            label="Working days"
            required
            className={"slatepencil-mt_4"}
            {...errorProps("workingWeek")}
          >
            <Checkbox.Group options={DAY_OPTIONS} />
          </Form.Item>

          {configuration.workingWeek.includes("sat") ? (
            <Entrance trigger={configuration.workingWeek.includes("sat")}>
              <Form.Item
                field="saturdayOff"
                data-field="saturdayOff"
                label="Saturday schedule"
                required
                {...errorProps("saturdayOff")}
              >
                <StaticChoice
                  id="saturdayOff"
                  options={SATURDAY_RULES.map((rule) => ({
                    label: rule.label,
                    value: rule.value,
                  }))}
                  placeholder="Choose a schedule"
                />
              </Form.Item>
            </Entrance>
          ) : null}

          <div
            className={
              "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4 sm:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
            }
          >
            <div>
              <Form.Item
                field="startTime"
                data-field="startTime"
                label="Start time"
                required
                {...errorProps("startTime")}
              >
                <TimePicker />
              </Form.Item>
            </div>
            <div>
              <Form.Item
                field="endTime"
                data-field="endTime"
                label="End time"
                required
                {...errorProps("endTime")}
              >
                <TimePicker />
              </Form.Item>
            </div>
          </div>
        </section>
      </Form>
    </StepLayout>
  );
}
