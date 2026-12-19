import { useEffect, useState } from "react";

import { countryDialCode } from "../../_lib/location/geo";
import type { ErrorMap } from "../../_lib/institution/validation";
import type { PeopleForm, IdentityForm } from "../types";
import { StepActions } from "../shared/step/step-actions";
import { StepLayout } from "../shared/step/step-layout";
import { Form, Input, Text } from "@repo/ui";
import { termsFor } from "@/lib/institution";

interface StepPeopleProps {
  identity: Pick<IdentityForm, "type" | "kind">;
  countryCode: string;
  people: PeopleForm;
  onChange: (patch: Partial<PeopleForm>) => void;
  errors: ErrorMap;
  onContinue: () => void;
}

// Only the admin contact blocks this step; the rest are optional.
const REQUIRED: ReadonlySet<keyof PeopleForm> = new Set(["adminContact"]);

export function StepPeople({
  countryCode,
  identity,
  people,
  onChange,
  errors,
  onContinue,
}: StepPeopleProps) {
  // The head is asked for by this institution's title for one: a principal, a vice-chancellor.
  const head = termsFor({ type: identity.type, kind: identity.kind, countryCode }).head.one;
  const [dialCode, setDialCode] = useState("");
  const [form] = Form.useForm<PeopleForm>();

  useEffect(() => {
    let cancelled = false;
    countryDialCode(countryCode).then((code) => {
      if (!cancelled) setDialCode(code);
    });
    return () => {
      cancelled = true;
    };
  }, [countryCode]);

  const field = (
    key: keyof PeopleForm,
    label: string,
    placeholder: string,
    inputMode?: "text" | "tel" | "email",
    type?: "email",
  ) => {
    const error = errors[key];
    const required = REQUIRED.has(key);
    return (
      <Form.Item
        field={key}
        data-field={key}
        label={label}
        required={required}
        validateStatus={error ? "error" : undefined}
        help={
          error ? (
            <Text
              color="danger"
              render={<span />}

              id={`${key}-error`}
              role="alert"
            >
              {error}
            </Text>
          ) : undefined
        }
      >
        <Input
          id={key}
          type={type}
          inputMode={inputMode}
          placeholder={placeholder}
          aria-invalid={error ? true : undefined}
          aria-required={required || undefined}
          aria-describedby={error ? `${key}-error` : undefined}
        />
      </Form.Item>
    );
  };

  return (
    <StepLayout
      title="Who manages it?"
      subtitle="Only the admin contact is required."
      footer={<StepActions onContinue={onContinue} errors={errors} />}
    >
      <Form
        form={form}
        layout="vertical"
        requiredSymbol={{ position: "end" }}
        initialValues={people}
        onValuesChange={onChange}
        noValidate
      >
        <div
          className={
            "slatepencil-d_grid slatepencil-grid-tc_repeat(1,_minmax(0,_1fr)) slatepencil-gap_4 sm:slatepencil-grid-tc_repeat(2,_minmax(0,_1fr))"
          }
        >
          {field("principalName", head, "Dr. Anita Rao")}
          {field("correspondentName", "Correspondent / Director", "R. Menon")}
          {field("adminContact", "Admin contact", "Email or phone", "text")}
          {field("financeContact", "Finance contact", "Optional", "text")}
          {field(
            "phone",
            "Phone number",
            dialCode ? `${dialCode} 98765 43210` : "98765 43210",
            "tel",
          )}
          {field("email", "Email", "office@school.edu", "email", "email")}
          <div className={"sm:slatepencil-grid-c_span_2_/_span_2"}>
            {field("website", "Website", "school.edu")}
          </div>
        </div>
      </Form>
    </StepLayout>
  );
}
