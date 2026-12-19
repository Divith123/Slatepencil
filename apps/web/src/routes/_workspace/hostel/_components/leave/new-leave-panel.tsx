import { useEffect, useState } from "react";

import { DatePicker, Field, Input, Text, Textarea } from "@repo/ui";

import { HOSTEL_LIMITS, leaveNights, leaveProblems, type StayDto } from "@/lib/domain/hostel";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { useBusy } from "@/lib/ui/busy";
import { fetchStays, requestLeave } from "../../_lib/hostel-api";

const RESIDENTS_SHOWN = 200;

/**
 * A leave being asked for: for whom, the night they leave and the day they are back. The same
 * rules the server applies are shown as the dates are chosen, so most mistakes are seen before
 * sending; the server still has the last word, for example on a clash with another leave.
 */
export function NewLeavePanel({ onDone, onClose }: { onDone: () => void; onClose: () => void }) {
  const terms = useTerms();
  const [residents, setResidents] = useState<StayDto[]>([]);
  const [studentId, setStudentId] = useState<string | null>(null);
  const [leavesOn, setLeavesOn] = useState<string | null>(null);
  const [returnsOn, setReturnsOn] = useState<string | null>(null);
  const [reason, setReason] = useState("");
  const [collectedBy, setCollectedBy] = useState("");
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    fetchStays({}, 0, RESIDENTS_SHOWN)
      .then((page) => {
        if (current) setResidents(page.stays);
      })
      .catch(() => undefined);
    return () => {
      current = false;
    };
  }, []);

  // The server knows the institution's own date; an empty `today` leaves the "not in the past" rule to it.
  const problems = leavesOn && returnsOn ? leaveProblems({ leavesOn, returnsOn, today: "" }) : [];
  const nights =
    leavesOn && returnsOn && problems.length === 0 ? leaveNights({ leavesOn, returnsOn }) : 0;

  async function save() {
    if (!studentId || !leavesOn || !returnsOn) return;
    await runBusy(async () => {
      setError(null);
      try {
        await requestLeave({
          studentId,
          leavesOn,
          returnsOn,
          reason: reason.trim(),
          collectedBy: collectedBy.trim(),
        });
        onDone();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That leave could not be saved.");
      }
    });
  }

  return (
    <FormPanel
      title="Ask for a leave"
      submitLabel="Ask for leave"
      busy={busy}
      submitDisabled={studentId === null || !leavesOn || !returnsOn || problems.length > 0}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <OptionSelect
          label={terms.person.one}
          value={studentId}
          placeholder={
            residents.length === 0 ? "Nobody has a bed yet" : `Choose ${lower(terms.person.one)}`
          }
          options={residents.map((one) => ({
            value: one.studentId,
            label: `${one.studentName} (${one.buildingName}, room ${one.roomLabel})`,
          }))}
          disabled={residents.length === 0}
          onChange={setStudentId}
        />
        <Field.Root>
          <Field.Label>Leaves on</Field.Label>
          <DatePicker
            aria-label="Leaves on"
            value={leavesOn}
            onChange={setLeavesOn}
            placeholder="The first night away"
          />
        </Field.Root>
        <Field.Root>
          <Field.Label>Back on</Field.Label>
          <DatePicker
            aria-label="Back on"
            value={returnsOn}
            minDate={leavesOn ?? undefined}
            onChange={setReturnsOn}
            placeholder="The day they are back"
          />
        </Field.Root>
        {problems.length > 0 ? (
          <Text color="danger" role="alert">
            {problems.join(" ")}
          </Text>
        ) : nights > 0 ? (
          <Text color="tertiary">{`${nights} ${nights === 1 ? "night" : "nights"} away.`}</Text>
        ) : null}
        <Field.Root>
          <Field.Label htmlFor="leave-reason">Reason</Field.Label>
          <Textarea
            id="leave-reason"
            resize="auto"
            maxRows={6}
            value={reason}
            onValueChange={setReason}
            maxLength={HOSTEL_LIMITS.reasonMax}
          />
        </Field.Root>
        <Field.Root>
          <Field.Label htmlFor="leave-collected">Taken by</Field.Label>
          <Input
            id="leave-collected"
            value={collectedBy}
            onValueChange={setCollectedBy}
            maxLength={HOSTEL_LIMITS.collectedByMax}
            placeholder={`A ${lower(terms.parent.one)}`}
          />
        </Field.Root>
      </div>
    </FormPanel>
  );
}
