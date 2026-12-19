import { FORM_LIMITS, type Answer, type FormQuestion } from "@/lib/domain/forms";
import {
  Checkbox,
  DatePicker,
  Field,
  Input,
  NumberStepper,
  Radio,
  RadioGroup,
  SegmentedControl,
  Text,
  Textarea,
} from "@repo/ui";

import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";

const RATINGS = Array.from({ length: FORM_LIMITS.ratingMax }, (_, index) => ({
  value: String(index + 1),
  label: String(index + 1),
}));

/** One question as a respondent answers it: what is asked, why, and the right control for the answer. */
export function QuestionField({
  question,
  number,
  value,
  error,
  disabled,
  onChange,
}: {
  question: FormQuestion;
  number: number;
  value: Answer | undefined;
  error: string | null;
  disabled: boolean;
  onChange: (next: Answer | undefined) => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const id = `answer-${question.id}`;
  const label = `${number}. ${question.label}${question.required ? "" : " (optional)"}`;

  let control;
  switch (question.type) {
    case "text":
      control = (
        <Input
          id={id}
          value={typeof value === "string" ? value : ""}
          maxLength={FORM_LIMITS.shortAnswer}
          autoComplete="off"
          disabled={disabled}
          onValueChange={(next) => onChange(next)}
        />
      );
      break;
    case "longText":
      control = (
        <Textarea
          id={id}
          resize="auto"
          maxRows={8}
          maxLength={FORM_LIMITS.longAnswer}
          disabled={disabled}
          value={typeof value === "string" ? value : ""}
          onValueChange={(next) => onChange(next)}
        />
      );
      break;
    case "number":
      control = (
        <NumberStepper
          id={id}
          controls="none"
          disabled={disabled}
          min={question.min ?? undefined}
          max={question.max ?? undefined}
          value={typeof value === "number" ? value : null}
          onValueChange={(next) => onChange(next ?? undefined)}
        />
      );
      break;
    case "date":
      control = (
        <DatePicker
          id={id}
          dateFormat={dateOrder}
          weekStartsOn={1}
          placeholder={datePlaceholder}
          disabled={disabled}
          value={typeof value === "string" ? value : null}
          onChange={(next) => onChange(next ?? undefined)}
        />
      );
      break;
    case "choice":
      control = (
        <RadioGroup
          aria-labelledby={`${id}-label`}
          value={typeof value === "string" ? value : ""}
          onValueChange={(next) => onChange(String(next))}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}
        >
          {question.options.map((option) => (
            <Radio key={option} value={option} disabled={disabled}>
              {option}
            </Radio>
          ))}
        </RadioGroup>
      );
      break;
    case "multi":
      control = (
        <fieldset
          aria-labelledby={`${id}-label`}
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-m_0 slatepencil-p_0 slatepencil-bd_none"
          }
        >
          {question.options.map((option) => {
            const picked = Array.isArray(value) ? value : [];
            return (
              <Checkbox
                key={option}
                variant="soft"
                disabled={disabled}
                checked={picked.includes(option)}
                onCheckedChange={(next) => {
                  const kept = next ? [...picked, option] : picked.filter((one) => one !== option);
                  onChange(kept.length === 0 ? undefined : kept);
                }}
              >
                {option}
              </Checkbox>
            );
          })}
        </fieldset>
      );
      break;
    case "yesNo":
      control = (
        <RadioGroup
          aria-labelledby={`${id}-label`}
          value={value === true ? "yes" : value === false ? "no" : ""}
          onValueChange={(next) => onChange(next === "yes")}
          className={"slatepencil-d_flex slatepencil-gap_5"}
        >
          <Radio value="yes" disabled={disabled}>
            Yes
          </Radio>
          <Radio value="no" disabled={disabled}>
            No
          </Radio>
        </RadioGroup>
      );
      break;
    case "rating":
      control = (
        <SegmentedControl
          aria-labelledby={`${id}-label`}
          value={typeof value === "number" ? String(value) : ""}
          options={RATINGS}
          disabled={disabled}
          onValueChange={(next) => onChange(Number(next))}
        />
      );
      break;
  }

  return (
    <Field.Root invalid={error !== null}>
      <Field.Label
        {...(["choice", "multi", "yesNo", "rating"].includes(question.type)
          ? { render: <span id={`${id}-label`} />, nativeLabel: false }
          : { htmlFor: id })}
      >
        {label}
      </Field.Label>
      {control}
      {question.help ? <Field.Description>{question.help}</Field.Description> : null}
      <Text color="tertiary">{`Asked because: ${question.why}`}</Text>
      {error ? <Field.Error match>{error}</Field.Error> : null}
    </Field.Root>
  );
}
