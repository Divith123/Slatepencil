import { useId, useState } from "react";

import { AuthField } from "../../../_auth/_components/fields/auth-field";
import { Entrance } from "../../../_components/layout/entrance";
import type { ErrorMap } from "../../_lib/institution/validation";
import type { IdentityForm, InstitutionType } from "../types";
import { FieldRow } from "../shared/fields/field-row";
import { StepActions } from "../shared/step/step-actions";
import { StepLayout } from "../shared/step/step-layout";
import { Button, IconChevronLeft, Input, Radio, Text } from "@repo/ui";
import { EDUCATION_TYPE_ICONS } from "@/routes/onboarding/_components/shared/fields/education-icons";
import { KINDS, defaultKind } from "@/lib/institution";

/** One question for the screen: heading and legend both read from here. */
const QUESTION = "What type of institution?";
const HINT = "Pick the closest match.";

const INSTITUTION_TYPES: {
  id: InstitutionType;
  label: string;
}[] = [
  { id: "school", label: "School" },
  { id: "college", label: "College" },
  { id: "university", label: "University" },
  { id: "training", label: "Training provider" },
  { id: "other", label: "Other" },
];

interface StepTypeProps {
  identity: IdentityForm;
  onChange: (patch: Partial<IdentityForm>) => void;
  errors: ErrorMap;
  onContinue: () => void;
}

export function StepType({ identity, onChange, errors, onContinue }: StepTypeProps) {
  const typeOptionPrefix = useId();
  const kindOptionPrefix = useId();
  const [asking, setAsking] = useState<"type" | "kind">("type");
  const kinds = identity.type === null ? [] : KINDS[identity.type];
  const typeLabel = INSTITUTION_TYPES.find((item) => item.id === identity.type)?.label ?? "";

  // A type with several kinds gets one more question, on a screen of its own: it is the same kind
  // of choice as the first, so it looks the same instead of hanging off the bottom of it.
  if (asking === "kind" && identity.type !== null && kinds.length > 1) {
    const Icon = EDUCATION_TYPE_ICONS[identity.type];
    return (
      <StepLayout
        title={`What kind of ${typeLabel.toLowerCase()}?`}
        subtitle="This sets the words we use, like class or programme."
        footer={<StepActions onContinue={onContinue} errors={errors} />}
      >
        <div className={"slatepencil-d_flex"}>
          <Button
            variant="ghost"
            size="sm"
            startIcon={<IconChevronLeft size="var(--t-icon-size-md)" />}
            onClick={() => setAsking("type")}
          >
            {`Change from ${typeLabel.toLowerCase()}`}
          </Button>
        </div>
        <FieldRow
          layout="horizontal"
          id="institution-kind"
          label={`What kind of ${typeLabel.toLowerCase()}?`}
          labelHidden
        >
          <Radio.Group
            className={
              "slatepencil-d_grid slatepencil-grid-tc_repeat(auto-fit,minmax(min(240px,_100%),1fr)) slatepencil-gap_3"
            }
            value={identity.kind || defaultKind(identity.type)}
            onValueChange={(value) => onChange({ kind: value })}
          >
            {kinds.map((option) => (
              <Radio
                key={option.id}
                variant="card"
                value={option.id}
                aria-labelledby={`${kindOptionPrefix}${option.id}`}
              >
                <span
                  className={
                    "slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-ai_center slatepencil-gap_3 slatepencil-pr_6"
                  }
                >
                  {Icon ? (
                    <Icon
                      size={32}
                      color="var(--t-font-color-tertiary)"
                      className={"slatepencil-flex-sh_0"}
                    />
                  ) : null}
                  <span
                    className={"slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"}
                  >
                    <Text weight="medium" render={<span />} id={`${kindOptionPrefix}${option.id}`}>
                      {option.label}
                    </Text>
                    <Text color="tertiary" render={<span />}>
                      {option.hint}
                    </Text>
                  </span>
                </span>
              </Radio>
            ))}
          </Radio.Group>
        </FieldRow>
      </StepLayout>
    );
  }

  return (
    <StepLayout
      title={QUESTION}
      subtitle={HINT}
      footer={
        <StepActions
          onContinue={kinds.length > 1 ? () => setAsking("kind") : onContinue}
          errors={errors}
          disableContinue={identity.type === null}
        />
      }
    >
      <FieldRow
        layout="horizontal"
        id="institution-type"
        label={QUESTION}
        labelHidden
        error={errors.type}
        required
      >
        <Radio.Group
          className={
            "slatepencil-d_grid slatepencil-grid-tc_repeat(auto-fit,minmax(min(240px,_100%),1fr)) slatepencil-gap_3"
          }
          value={identity.type ?? ""}
          onValueChange={(value) =>
            onChange({
              type: value as InstitutionType,
              kind: defaultKind(value as InstitutionType),
            })
          }
        >
          {INSTITUTION_TYPES.map((item) => {
            const Icon = EDUCATION_TYPE_ICONS[item.id];
            // The card variant owns the border, the hover and the checked
            // state, so selection reads from the radio itself.
            return (
              <Radio
                key={item.id}
                variant="card"
                value={item.id}
                aria-labelledby={`${typeOptionPrefix}${item.id}`}
              >
                <span
                  className={
                    "slatepencil-d_flex slatepencil-w_100% slatepencil-min-w_0px slatepencil-ai_center slatepencil-gap_3 slatepencil-pr_6"
                  }
                >
                  {Icon ? (
                    <Icon
                      size={32}
                      color="var(--t-font-color-tertiary)"
                      className={"slatepencil-flex-sh_0"}
                    />
                  ) : null}
                  <span
                    className={"slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"}
                  >
                    <Text weight="medium" render={<span />} id={`${typeOptionPrefix}${item.id}`}>
                      {item.label}
                    </Text>
                  </span>
                </span>
              </Radio>
            );
          })}
        </Radio.Group>
      </FieldRow>

      {identity.type === "other" ? (
        <Entrance trigger={identity.type}>
          <AuthField
            layout="horizontal"
            id="institution-type-other"
            className={"slatepencil-max-w_384px"}
            label="Your institution type"
            error={errors.otherType}
          >
            <Input
              id="institution-type-other"
              value={identity.otherType}
              onValueChange={(value) => onChange({ otherType: value })}
              placeholder="e.g. Vocational centre"
              aria-invalid={errors.otherType ? true : undefined}
              aria-describedby={errors.otherType ? "institution-type-other-error" : undefined}
            />
          </AuthField>
        </Entrance>
      ) : null}
    </StepLayout>
  );
}
