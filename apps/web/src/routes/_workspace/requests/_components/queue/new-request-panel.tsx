import { useState } from "react";
import {
  REQUEST_TYPES,
  REQUEST_TYPE_IDS,
  serviceDaysOf,
  type RequestChannel,
  type RequestDto,
  type RequestPriority,
  type RequestType,
} from "@/lib/domain/requests";
import { DatePicker, Field, Input, SegmentedControl, Textarea } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { StudentField } from "@/routes/_components/forms/fields/student-field";
import { usePhrase } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { DECIDERS, typeLabel } from "../../_lib/presentation";
import { raiseRequest } from "../../_lib/requests-api";
import { useDateOrder, useDatePlaceholder } from "@/lib/time/date-format-context";
import type { StudentSummary } from "@/lib/directory/students";

const TYPE_OPTIONS = REQUEST_TYPE_IDS.map((type) => ({ value: type, label: typeLabel(type) }));

const CHANNELS = [
  { value: "desk", label: "At the desk" },
  { value: "phone", label: "Phone" },
  { value: "email", label: "E-mail" },
] as const;

const PRIORITIES = [
  { value: "normal", label: "Normal" },
  { value: "urgent", label: "Urgent" },
] as const;

/**
 * Raises a request for someone at the desk, on the phone or by e-mail. The type decides who it
 * goes to and when it is due; the form says both before it is sent.
 */
export function NewRequestPanel({
  onRaised,
  onClose,
}: {
  onRaised: (request: RequestDto) => void;
  onClose: () => void;
}) {
  const dateOrder = useDateOrder();
  const datePlaceholder = useDatePlaceholder();
  const say = usePhrase();
  const [type, setType] = useState<RequestType>("leave");
  const [subject, setSubject] = useState("");
  const [details, setDetails] = useState("");
  const [picked, setPicked] = useState<StudentSummary | null>(null);
  const [fromDate, setFromDate] = useState<string | null>(null);
  const [toDate, setToDate] = useState<string | null>(null);
  const [priority, setPriority] = useState<RequestPriority>("normal");
  const [channel, setChannel] = useState<RequestChannel>("desk");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);
  const info = REQUEST_TYPES[type];

  const missing =
    subject.trim() === "" ||
    (info.needsStudent && picked === null) ||
    (info.needsDates && (fromDate === null || toDate === null));

  async function save() {
    if (missing) return;
    await runBusy(async () => {
      setError(null);
      try {
        onRaised(
          await raiseRequest({
            type,
            subject,
            details,
            studentId: picked?.id,
            fromDate: info.needsDates ? (fromDate ?? undefined) : undefined,
            toDate: info.needsDates ? (toDate ?? undefined) : undefined,
            priority,
            channel,
          }),
        );
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The request could not be raised.");
      }
    });
  }

  const days = serviceDaysOf(type, priority);

  return (
    <FormPanel
      title="New request"
      submitLabel="Raise request"
      busy={busy}
      submitDisabled={missing}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <Field.Root>
          <Field.Label htmlFor="request-type">What it is about</Field.Label>
          <OptionSelect
            id="request-type"
            value={type}
            options={TYPE_OPTIONS}
            onChange={(next) => next && setType(next as RequestType)}
          />
          <Field.Description>
            {`${say(info.hint)}. Goes to: ${DECIDERS[type].toLowerCase()}, due in ${days} ${days === 1 ? "day" : "days"}.`}
          </Field.Description>
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="request-subject">Title</Field.Label>
          <Input
            id="request-subject"
            value={subject}
            onValueChange={setSubject}
            maxLength={120}
            autoComplete="off"
          />
        </Field.Root>
        <StudentField
          id="request-student-search"
          value={picked}
          optional={!info.needsStudent}
          onChange={setPicked}
        />
        {info.needsDates ? (
          <div className={"slatepencil-d_grid slatepencil-grid-tc_1fr_1fr slatepencil-gap_2"}>
            <Field.Root>
              <Field.Label htmlFor="request-from">First day</Field.Label>
              <DatePicker
                id="request-from"
                size="sm"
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
              <Field.Label htmlFor="request-to">Last day</Field.Label>
              <DatePicker
                id="request-to"
                size="sm"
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
          <Field.Label htmlFor="request-details">Details</Field.Label>
          <Textarea
            id="request-details"
            value={details}
            onValueChange={setDetails}
            resize="auto"
            maxRows={10}
            maxLength={4000}
          />
        </Field.Root>
        <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_3"}>
          <SegmentedControl
            aria-label="How it came in"
            value={channel}
            onValueChange={(next) => setChannel(next as RequestChannel)}
            options={CHANNELS}
          />
          <SegmentedControl
            aria-label="Priority"
            value={priority}
            onValueChange={(next) => setPriority(next === "urgent" ? "urgent" : "normal")}
            options={PRIORITIES}
          />
        </div>
      </div>
    </FormPanel>
  );
}
