import { useEffect, useState } from "react";

import { Button, Field, Input, Text } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchSeats } from "../../_lib/admissions-api";
import { MOVE_LABELS } from "../../_lib/format";
import { type Applicant, type ApplicantStage, type Seat } from "../../_lib/types";
import { useBusy } from "@/lib/ui/busy";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

/** What has to be decided before a move can be made: where an offer is, why it ends, or the number to enrol under. */
export type Choosing = { kind: "offer" } | { kind: "end"; to: ApplicantStage } | { kind: "enrol" };

/** What the question a move asks is headed, wherever it is asked: the board or the record. */
export function choosingTitle(choosing: Choosing, applicant: Applicant): string {
  if (choosing.kind === "offer") return `Make an offer to ${applicant.firstName}`;
  if (choosing.kind === "enrol") return `Enrol ${applicant.firstName}`;
  return choosing.to === "declined"
    ? `Decline ${fullName(applicant)}`
    : `${fullName(applicant)} withdraws`;
}

/** How full a section is, in a few words. */
function seatText(seat: Seat): string {
  if (seat.left === null) return `${seat.name} (no limit)`;
  if (seat.left <= 0) return `${seat.name} (full)`;
  return `${seat.name} (${seat.left} of ${seat.capacity} places left)`;
}

/**
 * The questions a move can ask, and the buttons that settle them: making an offer shows how many
 * places each section has left; ending an application asks why; enrolling asks for the number the
 * new student will go by. The server still decides: a refusal is shown here in its own words.
 * It serves the record's pipeline and the board alike, so the same move asks the same things.
 */
export function StageChoice({
  choosing,
  applicant,
  move,
  enroll,
  onFail,
  onCancel,
  onDone,
}: {
  choosing: Choosing;
  applicant: Pick<
    Applicant,
    "id" | "firstName" | "className" | "offerSectionName" | "guardianName"
  >;
  move: (to: ApplicantStage, extra?: { reason?: string; sectionId?: string }) => Promise<void>;
  /** Makes them a student; resolves to the new student's id. */
  enroll: (admissionNumber: string) => Promise<string>;
  /** The places left could not be read. */
  onFail: (failure: unknown) => void;
  onCancel: () => void;
  /** The move was made; `studentId` is set when it made a student. */
  onDone: (studentId?: string) => void;
}) {
  const terms = useTerms();
  const [seats, setSeats] = useState<Seat[] | null>(null);
  const [sectionId, setSectionId] = useState("");
  const [reason, setReason] = useState("");
  const [number, setNumber] = useState("");
  const [busy, runBusy] = useBusy();
  const [problem, setProblem] = useState<string | null>(null);

  // The places left are read when the offer form opens, so they are the figures of that moment.
  useEffect(() => {
    if (choosing.kind !== "offer") return;
    let current = true;
    setSeats(null);
    fetchSeats(applicant.id)
      .then((found) => {
        if (!current) return;
        setSeats(found);
        const open = found.find((seat) => seat.left === null || seat.left > 0);
        setSectionId(open?.id ?? found[0]?.id ?? "");
      })
      .catch((failure: unknown) => current && onFail(failure));
    return () => {
      current = false;
    };
  }, [choosing.kind, applicant.id, onFail]);

  async function run(action: () => Promise<string | undefined>) {
    await runBusy(async () => {
      setProblem(null);
      try {
        onDone(await action());
      } catch (failure) {
        // A refusal is the rule talking, and the person is told in its words, beside what they did.
        setProblem(failure instanceof Error ? failure.message : "That could not be done.");
      }
    });
  }

  const group = lower(terms.group.one);
  const section = lower(terms.section.one);
  const chosen = seats?.find((seat) => seat.id === sectionId);
  const canOffer = chosen !== undefined && (chosen.left === null || chosen.left > 0);

  return (
    <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
      {choosing.kind === "offer" ? (
        <>
          <Field.Root>
            <Field.Label>{`Offer a place in which ${section}?`}</Field.Label>
            {seats === null ? (
              <Text color="tertiary">Checking the places left…</Text>
            ) : seats.length === 0 ? (
              <Text color="tertiary">
                {`Choose the ${group} they are applying for first, and add ${terms.section.many.toLowerCase()} to it.`}
              </Text>
            ) : (
              <OptionSelect
                label={terms.section.one}
                value={sectionId}
                options={seats.map((seat) => ({
                  value: seat.id,
                  label: seatText(seat),
                  disabled: seat.left !== null && seat.left <= 0,
                }))}
                onChange={(next) => next && setSectionId(next)}
              />
            )}
          </Field.Root>
          {chosen && !canOffer ? (
            <Text color="danger" role="alert">{`${section} ${chosen.name} is full.`}</Text>
          ) : null}
        </>
      ) : null}

      {choosing.kind === "end" ? (
        <Field.Root>
          <Field.Label>
            {choosing.to === "declined"
              ? "Why is the place declined?"
              : "Why are they withdrawing?"}
          </Field.Label>
          <Input
            aria-label="Reason"
            value={reason}
            onValueChange={setReason}
            placeholder={
              choosing.to === "declined"
                ? "e.g. No seat in that year"
                : "e.g. Moved to another city"
            }
            maxLength={300}
          />
        </Field.Root>
      ) : null}

      {choosing.kind === "enrol" ? (
        <>
          <Field.Root>
            <Field.Label>{`${terms.idNumber} (optional)`}</Field.Label>
            <Input
              aria-label={terms.idNumber}
              value={number}
              onValueChange={setNumber}
              placeholder="Leave empty to add it later"
              maxLength={40}
            />
          </Field.Root>
          <Text color="tertiary">
            {`This adds ${applicant.firstName} as a ${lower(terms.person.one)} in ${applicant.className ?? group}, ${section} ${applicant.offerSectionName ?? ""}, with ${applicant.guardianName || "their contact"} as ${lower(terms.guardian.one)}.`}
          </Text>
        </>
      ) : null}

      {problem ? (
        <Text color="danger" role="alert">
          {problem}
        </Text>
      ) : null}
      <div className={"slatepencil-d_flex slatepencil-jc_flex-end slatepencil-gap_2"}>
        <Button size="sm" variant="outline" disabled={busy} onClick={onCancel}>
          Cancel
        </Button>
        <Button
          size="sm"
          variant="solid"
          color={choosing.kind === "end" ? "danger" : "accent"}
          loading={busy}
          disabled={
            (choosing.kind === "offer" && !canOffer) ||
            (choosing.kind === "end" && reason.trim() === "")
          }
          onClick={() => {
            if (choosing.kind === "offer") {
              void run(async () => {
                await move("offered", { sectionId });
                return undefined;
              });
            } else if (choosing.kind === "end") {
              void run(async () => {
                await move(choosing.to, { reason });
                return undefined;
              });
            } else {
              void run(() => enroll(number));
            }
          }}
        >
          {choosing.kind === "offer"
            ? "Make the offer"
            : choosing.kind === "end"
              ? MOVE_LABELS[choosing.to]
              : "Enrol"}
        </Button>
      </div>
    </div>
  );
}
