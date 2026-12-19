import type { PortalFormItemDto, PortalFormState } from "@/lib/domain/forms";
import { Button, Card, PageContent, Section, Text } from "@repo/ui";

import { usePhrase } from "@/lib/institution/terms-context";
import { useFormatDate } from "@/lib/time/date-format-context";
import { kindLabel } from "../../../_workspace/forms/_lib/format";
import { CardHeading } from "../shell/card-heading";
import { PortalEmpty } from "../shell/portal-empty";

type TagColor = "green" | "amber" | "red" | "sky" | "gray";

/** How a form stands, in the words the parent who answers it reads. */
export const PORTAL_STATE: Record<PortalFormState, { label: string; color: TagColor }> = {
  waiting: { label: "Waiting for you", color: "amber" },
  renew: { label: "Please agree again", color: "sky" },
  answered: { label: "Answered", color: "green" },
  given: { label: "You agreed", color: "green" },
  declined: { label: "You declined", color: "gray" },
  withdrawn: { label: "You took it back", color: "gray" },
  erased: { label: "Answered", color: "green" },
  closed: { label: "Closed", color: "gray" },
};

const WAITING = new Set<PortalFormState>(["waiting", "renew"]);

function FormCard({ form }: { form: PortalFormItemDto }) {
  const formatDate = useFormatDate();
  const state = PORTAL_STATE[form.state];
  const waiting = WAITING.has(form.state);
  return (
    <Card.Root width="full">
      <Card.Content>
        <article
          aria-label={`${form.name}, for ${form.personName}`}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
        >
          <CardHeading
            title={form.name}
            about={`${form.personName} · ${kindLabel(form.kind)}`}
            tag={state}
          />
          {form.description ? (
            <Text color="secondary" className={"slatepencil-white-space_pre-wrap"}>
              {form.description}
            </Text>
          ) : null}
          {waiting && form.closesOn ? (
            <Text color="tertiary">{`Please answer by ${formatDate(form.closesOn)}.`}</Text>
          ) : null}
          <div>
            <Button
              href={`/portal/forms/${form.formId}/${form.personId}`}
              variant={waiting ? "solid" : "outline"}
              color={waiting ? "accent" : undefined}
            >
              {waiting ? "Answer" : "Look again"}
            </Button>
          </div>
        </article>
      </Card.Content>
    </Card.Root>
  );
}

/** What the school asks a parent to answer, what waits first, and what they already answered. */
export function FormsView({ forms }: { forms: PortalFormItemDto[] }) {
  const say = usePhrase();
  const waiting = forms.filter((one) => WAITING.has(one.state));
  const rest = forms.filter((one) => !WAITING.has(one.state));

  return (
    <PageContent>
      <Section.Root>
        <Section.Header
          title="Forms"
          description={
            forms.length === 0
              ? undefined
              : waiting.length === 0
                ? "Nothing is waiting for you."
                : `${waiting.length} waiting for you.`
          }
        />
        {forms.length === 0 ? (
          <PortalEmpty
            mascot="cat"
            title="No forms for you"
            description={say(
              "When the {institution} needs an answer or your permission for your child, it shows up here.",
            )}
          />
        ) : (
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            {[...waiting, ...rest].map((form) => (
              <FormCard key={`${form.formId}-${form.personId}`} form={form} />
            ))}
          </div>
        )}
      </Section.Root>
    </PageContent>
  );
}
