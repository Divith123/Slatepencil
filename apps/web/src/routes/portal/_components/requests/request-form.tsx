import { useState } from "react";
import {
  REQUEST_TYPES,
  REQUEST_TYPE_IDS,
  type PortalRequestDto,
  type RequestType,
} from "@/lib/domain/requests";
import { Button, Card, DatePicker, Field, Heading, Input, Text, Textarea } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { typeLabel } from "../../../_workspace/requests/_lib/presentation";
import { askSchool } from "../../_lib/requests-api";
import { usePortal } from "../shell/portal-context";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";

const TYPE_OPTIONS = REQUEST_TYPE_IDS.map((type) => ({ value: type, label: typeLabel(type) }));

/**
 * What a parent asks the school for: leave for a child, a certificate, a question about fees, or
 * a complaint for the head. The school answers in the request itself.
 */
export function RequestForm({
  onAsked,
  onCancel,
}: {
  onAsked: (request: PortalRequestDto) => void;
  onCancel: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const { children } = usePortal();
  const [type, setType] = useState<RequestType>("leave");
  const [studentId, setStudentId] = useState<string | null>(children[0]?.id ?? null);
  const [subject, setSubject] = useState("");
  const [details, setDetails] = useState("");
  const [fromDate, setFromDate] = useState<string | null>(null);
  const [toDate, setToDate] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const info = REQUEST_TYPES[type];
  const terms = useTerms();
  const say = usePhrase();
  const place = lower(terms.institution.one);

  const missing =
    subject.trim() === "" ||
    (info.needsStudent && studentId === null) ||
    (info.needsDates && (fromDate === null || toDate === null));

  async function send() {
    if (missing) return;
    await runBusy(async () => {
      setError(null);
      try {
        onAsked(
          await askSchool({
            type,
            subject,
            details,
            studentId: studentId ?? undefined,
            fromDate: info.needsDates ? (fromDate ?? undefined) : undefined,
            toDate: info.needsDates ? (toDate ?? undefined) : undefined,
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "Your request could not be sent.");
      }
    });
  }

  return (
    <Card.Root width="full">
      <Card.Content>
        <form
          aria-label={`Ask the ${place}`}
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
          onSubmit={(event) => {
            event.preventDefault();
            void send();
          }}
        >
          <Heading level={3} size="md">
            {`Ask the ${place}`}
          </Heading>
          <div
            className={
              "slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3 mdDown:slatepencil-grid-tc_1fr"
            }
          >
            <Field.Root>
              <Field.Label htmlFor="ask-type">About</Field.Label>
              <OptionSelect
                id="ask-type"
                value={type}
                options={TYPE_OPTIONS}
                onChange={(next) => next && setType(next as RequestType)}
              />
              <Field.Description>{say(info.hint)}</Field.Description>
            </Field.Root>
            {children.length > 1 || !info.needsStudent ? (
              <Field.Root>
                <Field.Label htmlFor="ask-child">Child</Field.Label>
                <OptionSelect
                  id="ask-child"
                  value={studentId}
                  noneLabel={info.needsStudent ? undefined : "Not about one child"}
                  options={children.map((child) => ({ value: child.id, label: child.name }))}
                  onChange={setStudentId}
                />
              </Field.Root>
            ) : null}
          </div>
          <Field.Root>
            <Field.Label htmlFor="ask-subject">In a few words</Field.Label>
            <Input
              id="ask-subject"
              value={subject}
              onValueChange={setSubject}
              maxLength={120}
              autoComplete="off"
            />
          </Field.Root>
          {info.needsDates ? (
            <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_3"}>
              <Field.Root>
                <Field.Label htmlFor="ask-from">First day away</Field.Label>
                <DatePicker
                  id="ask-from"
                  dateFormat={dateOrder}
                  weekStartsOn={1}
                  placeholder={datePlaceholder}
                  value={fromDate}
                  onChange={(next) => {
                    setFromDate(next);
                    if (next && (toDate === null || toDate < next)) setToDate(next);
                  }}
                />
              </Field.Root>
              <Field.Root>
                <Field.Label htmlFor="ask-to">Last day away</Field.Label>
                <DatePicker
                  id="ask-to"
                  dateFormat={dateOrder}
                  weekStartsOn={1}
                  placeholder={datePlaceholder}
                  minDate={fromDate ?? undefined}
                  value={toDate}
                  onChange={setToDate}
                />
              </Field.Root>
            </div>
          ) : null}
          <Field.Root>
            <Field.Label htmlFor="ask-details">{`Anything the ${place} should know`}</Field.Label>
            <Textarea
              id="ask-details"
              value={details}
              onValueChange={setDetails}
              resize="auto"
              maxRows={10}
              maxLength={4000}
            />
          </Field.Root>
          {info.confidential ? (
            <Text color="tertiary">
              {`Only the head of the ${place} and the administrators read a complaint.`}
            </Text>
          ) : null}
          {error ? <Text color="danger">{error}</Text> : null}
          <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
            <Button variant="ghost" onClick={onCancel}>
              Cancel
            </Button>
            <Button type="submit" variant="solid" color="accent" loading={busy} disabled={missing}>
              Send
            </Button>
          </div>
        </form>
      </Card.Content>
    </Card.Root>
  );
}
