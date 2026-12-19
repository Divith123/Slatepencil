import {
  FORM_LIMITS,
  QUESTION_TYPES,
  hasOptions,
  type FormQuestion,
  type QuestionType,
} from "@/lib/domain/forms";
import {
  Button,
  Card,
  Checkbox,
  Field,
  IconPlus,
  IconTrash,
  Input,
  LightIconButton,
  NumberStepper,
  Text,
} from "@repo/ui";

import { ItemHeader } from "@/routes/_components/forms/frames/item-header";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";

const ICON = "var(--t-icon-size-md)";
const TYPES = QUESTION_TYPES.map((one) => ({ value: one.id, label: one.label }));

/**
 * One question of a form being written: what it asks, why it is asked, what kind of answer it takes
 * and whether an answer is needed. `locked` holds the kind of a question that has already gone out,
 * since the answers already given are of that kind.
 */
export function QuestionCard({
  question,
  number,
  last,
  locked,
  onChange,
  onRetype,
  onMove,
  onRemove,
}: {
  question: FormQuestion;
  number: number;
  last: boolean;
  locked: boolean;
  onChange: (patch: Partial<FormQuestion>) => void;
  onRetype: (type: QuestionType) => void;
  onMove: (by: -1 | 1) => void;
  onRemove: () => void;
}) {
  const at = `Question ${number}`;
  const row = "slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2";
  const setOption = (index: number, text: string) =>
    onChange({ options: question.options.map((one, place) => (place === index ? text : one)) });

  return (
    <Card.Root width="full">
      <Card.Content>
        <section
          aria-label={at}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4"}
        >
          <ItemHeader
            noun="question"
            number={number}
            last={last}
            onMove={onMove}
            onRemove={onRemove}
          >
            <div className={"slatepencil-w_180px"}>
              <OptionSelect
                label={`Kind of answer for question ${number}`}
                value={question.type}
                options={TYPES}
                disabled={locked}
                onChange={(next) => next && onRetype(next as QuestionType)}
              />
            </div>
          </ItemHeader>

          <Field.Root>
            <Field.Label htmlFor={`${question.id}-label`}>What do you ask</Field.Label>
            <Input
              id={`${question.id}-label`}
              value={question.label}
              maxLength={FORM_LIMITS.label}
              autoComplete="off"
              placeholder="e.g. What size is the shirt?"
              onValueChange={(label) => onChange({ label })}
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor={`${question.id}-why`}>Why you ask it</Field.Label>
            <Input
              id={`${question.id}-why`}
              value={question.why}
              maxLength={FORM_LIMITS.why}
              autoComplete="off"
              placeholder="Whoever answers reads this beside the question"
              onValueChange={(why) => onChange({ why })}
            />
          </Field.Root>
          <Field.Root>
            <Field.Label htmlFor={`${question.id}-help`}>Hint (optional)</Field.Label>
            <Input
              id={`${question.id}-help`}
              value={question.help}
              maxLength={FORM_LIMITS.help}
              autoComplete="off"
              onValueChange={(help) => onChange({ help })}
            />
          </Field.Root>

          {hasOptions(question.type) ? (
            <fieldset
              className={
                "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-m_0 slatepencil-p_0 slatepencil-bd_none"
              }
            >
              <Text render={<legend />} weight="medium">
                Choices
              </Text>
              {question.options.map((option, index) => (
                // The place in the list is a choice's only identity while it is being typed.
                <div key={index} className={row}>
                  <Input
                    aria-label={`Choice ${index + 1} of question ${number}`}
                    value={option}
                    maxLength={FORM_LIMITS.option}
                    autoComplete="off"
                    className={"slatepencil-flex_1"}
                    onValueChange={(text) => setOption(index, text)}
                  />
                  <LightIconButton
                    aria-label={`Remove choice ${index + 1} of question ${number}`}
                    tooltip="Remove choice"
                    disabled={question.options.length <= 2}
                    onClick={() =>
                      onChange({ options: question.options.filter((_, place) => place !== index) })
                    }
                  >
                    <IconTrash />
                  </LightIconButton>
                </div>
              ))}
              <div>
                <Button
                  variant="ghost"
                  disabled={question.options.length >= FORM_LIMITS.options}
                  startIcon={<IconPlus size={ICON} />}
                  onClick={() => onChange({ options: [...question.options, ""] })}
                >
                  Add a choice
                </Button>
              </div>
            </fieldset>
          ) : null}

          {question.type === "number" ? (
            <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_4"}>
              <Field.Root>
                <Field.Label htmlFor={`${question.id}-min`}>Lowest allowed</Field.Label>
                <NumberStepper
                  id={`${question.id}-min`}
                  controls="none"
                  value={question.min}
                  onValueChange={(min) => onChange({ min })}
                />
              </Field.Root>
              <Field.Root>
                <Field.Label htmlFor={`${question.id}-max`}>Highest allowed</Field.Label>
                <NumberStepper
                  id={`${question.id}-max`}
                  controls="none"
                  value={question.max}
                  onValueChange={(max) => onChange({ max })}
                />
              </Field.Root>
            </div>
          ) : null}

          <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_5"}>
            <Checkbox
              variant="soft"
              checked={question.required}
              onCheckedChange={(required) => onChange({ required })}
            >
              An answer is needed
            </Checkbox>
            <Checkbox
              variant="soft"
              checked={question.sensitive}
              onCheckedChange={(sensitive) => onChange({ sensitive })}
            >
              Sensitive, so it needs consent
            </Checkbox>
          </div>
        </section>
      </Card.Content>
    </Card.Root>
  );
}
