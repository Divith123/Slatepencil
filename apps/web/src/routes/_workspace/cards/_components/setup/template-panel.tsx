import { useState } from "react";

import { Button, Field, Input, NumberStepper, SegmentedControl, Tag, Text } from "@repo/ui";

import {
  CARD_ACCENTS,
  CARD_LIMITS,
  type CardAccent,
  type HolderKind,
  type TemplateDto,
} from "@/lib/domain/cards";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useTerms } from "@/lib/institution/terms-context";
import { useSaveAction } from "@/lib/ui/save-action";
import { addTemplate, saveTemplate, setTemplateRetired } from "../../_lib/cards-api";

/**
 * What a kind of card looks like and how long it is good for. Changing it changes the cards made
 * from now on; a card already made keeps the look and length it was made with. What a card opens
 * is not part of it: that is the doors it is given.
 */
export function TemplatePanel({
  template,
  onDone,
  onClose,
}: {
  template: TemplateDto | null;
  onDone: () => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [name, setName] = useState(template?.name ?? "");
  const [holder, setHolder] = useState<HolderKind>(template?.holder ?? "student");
  const [months, setMonths] = useState<number>(template?.validMonths ?? 12);
  const [footer, setFooter] = useState(template?.footer ?? "");
  const [accent, setAccent] = useState<CardAccent>(template?.accent ?? "sky");
  const { busy, error, run } = useSaveAction();

  const payload = { name: name.trim(), holder, validMonths: months, footer: footer.trim(), accent };

  return (
    <FormPanel
      title={template ? "Template" : "Add a template"}
      submitLabel={template ? "Save" : "Add template"}
      busy={busy}
      submitDisabled={name.trim() === "" || months < 1 || months > CARD_LIMITS.maxMonths}
      error={error}
      secondary={
        template ? (
          <Button
            type="button"
            disabled={busy}
            onClick={() =>
              void run(
                () => setTemplateRetired(template.id, !template.retired),
                "That could not be done.",
                onDone,
              )
            }
          >
            {template.retired ? "Use again" : "Stop using"}
          </Button>
        ) : undefined
      }
      onSubmit={() =>
        void run(
          () => (template ? saveTemplate(template.id, payload) : addTemplate(payload)),
          "That template could not be saved.",
          onDone,
        )
      }
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="template-name">Name</Field.Label>
          <Input
            id="template-name"
            value={name}
            onValueChange={setName}
            maxLength={CARD_LIMITS.nameMax}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>For</Field.Label>
          <SegmentedControl
            aria-label="Whose cards"
            value={holder}
            onValueChange={(next) => setHolder(next === "staff" ? "staff" : "student")}
            options={[
              { value: "student", label: terms.person.many },
              { value: "staff", label: "Staff" },
            ]}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="template-months">Good for (months)</Field.Label>
          <NumberStepper
            id="template-months"
            aria-label="Months a card is good for"
            min={1}
            max={CARD_LIMITS.maxMonths}
            value={months}
            onValueChange={(next) => setMonths(Math.trunc(next ?? 1))}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="template-footer">Line along the foot (optional)</Field.Label>
          <Input
            id="template-footer"
            value={footer}
            onValueChange={setFooter}
            maxLength={CARD_LIMITS.footerMax}
            placeholder="If found, return to the front office."
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="template-accent">Colour</Field.Label>
          <OptionSelect
            id="template-accent"
            value={accent}
            options={CARD_ACCENTS.map((one) => ({
              value: one,
              label: one[0]?.toUpperCase() + one.slice(1),
            }))}
            onChange={(next) => setAccent((next as CardAccent | null) ?? "sky")}
          />
          <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}>
            <Tag color={accent} weight="medium">
              {name.trim() || "Card"}
            </Tag>
            <Text color="tertiary">The colour of the band across the top of the card.</Text>
          </div>
        </Field.Root>
      </div>
    </FormPanel>
  );
}
