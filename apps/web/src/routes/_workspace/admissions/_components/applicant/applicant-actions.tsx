import { useState } from "react";

import { Button, Dialog, Dropdown, IconChevronDown, Text } from "@repo/ui";

import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { ENDING, MOVE_LABELS, isStepBack, moveLabel } from "../../_lib/format";
import type { Applicant, ApplicantStage } from "../../_lib/types";
import type { ApplicantRecord } from "../../_lib/use-applicant-record";
import { StageChoice, choosingTitle, type Choosing } from "./stage-choice";

/** Whether a move asks a question before it can be made: a section, a reason, or a number. */
function asksOf(to: ApplicantStage): Choosing | null {
  if (to === "offered") return { kind: "offer" };
  if (ENDING.includes(to)) return { kind: "end", to };
  return null;
}

/**
 * What can be done to an application, in one place: the move that carries it forward leads as a
 * single button, and everything else — stepping back, declining, a withdrawal the family asked
 * for — sits under "More moves", with the ends set apart in red. The server lists the moves that
 * are allowed, so nothing here can offer one it would refuse; a move that needs an answer first
 * asks it in the same dialog the board uses.
 */
export function ApplicantActions({
  record,
  applicant,
  canEnroll,
  onEnrolled,
  size = "sm",
}: {
  record: ApplicantRecord;
  applicant: Applicant;
  canEnroll: boolean;
  onEnrolled: (studentId: string) => void;
  size?: "sm" | "md";
}) {
  const terms = useTerms();
  const [choosing, setChoosing] = useState<Choosing | null>(null);
  const [problem, setProblem] = useState<string | null>(null);

  const onward = applicant.nextStages.filter((stage) => !ENDING.includes(stage));
  // The step forward leads; a step back is quieter, and is never mistaken for one.
  const forward = onward.filter((stage) => !isStepBack(applicant.stage, stage));
  const back = onward.filter((stage) => isStepBack(applicant.stage, stage));
  const ends = applicant.nextStages.filter((stage) => ENDING.includes(stage));
  const enrol = applicant.stage === "accepted" && canEnroll;
  const leading = forward[0];
  const rest = [...forward.slice(1), ...back];

  async function moveNow(to: ApplicantStage) {
    setProblem(null);
    try {
      await record.move(to);
    } catch (failure) {
      setProblem(failure instanceof Error ? failure.message : "That could not be done.");
    }
  }

  function ask(next: Choosing | null) {
    setProblem(null);
    setChoosing(next);
  }

  // Nothing left to do, and nothing went wrong: the record says so on its own Application tab.
  if (applicant.nextStages.length === 0 && !enrol) return null;

  return (
    <>
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
        }
      >
        {leading !== undefined ? (
          <Button
            size={size}
            variant="solid"
            color="accent"
            onClick={() => {
              const asked = asksOf(leading);
              if (asked) ask(asked);
              else void moveNow(leading);
            }}
          >
            {moveLabel(applicant.stage, leading)}
          </Button>
        ) : null}
        {leading === undefined && enrol ? (
          <Button size={size} variant="solid" color="accent" onClick={() => ask({ kind: "enrol" })}>
            {`Enrol as a ${lower(terms.person.one)}`}
          </Button>
        ) : null}
        {rest.length > 0 || ends.length > 0 ? (
          <Dropdown.Root type="menu">
            <Dropdown.Trigger
              render={
                <Button size={size} variant="outline" endIcon={<IconChevronDown />}>
                  More moves
                </Button>
              }
            />
            <Dropdown.Content align="end">
              {rest.length > 0 ? (
                <Dropdown.Section>
                  {rest.map((stage) => (
                    <Dropdown.ActionItem
                      key={stage}
                      onClick={() => {
                        const asked = asksOf(stage);
                        if (asked) ask(asked);
                        else void moveNow(stage);
                      }}
                    >
                      {moveLabel(applicant.stage, stage)}
                    </Dropdown.ActionItem>
                  ))}
                </Dropdown.Section>
              ) : null}
              {ends.length > 0 ? (
                <Dropdown.Section>
                  {ends.map((stage) => (
                    <Dropdown.ActionItem
                      key={stage}
                      color="danger"
                      onClick={() => ask({ kind: "end", to: stage })}
                    >
                      {MOVE_LABELS[stage]}
                    </Dropdown.ActionItem>
                  ))}
                </Dropdown.Section>
              ) : null}
            </Dropdown.Content>
          </Dropdown.Root>
        ) : null}
        {enrol && leading !== undefined ? (
          <Button size={size} variant="outline" onClick={() => ask({ kind: "enrol" })}>
            {`Enrol as a ${lower(terms.person.one)}`}
          </Button>
        ) : null}
      </div>
      {problem && choosing === null ? (
        <Text color="danger" role="alert">
          {problem}
        </Text>
      ) : null}
      <Dialog.Root
        open={choosing !== null}
        onOpenChange={(next) => {
          if (!next) ask(null);
        }}
        disablePointerDismissal
      >
        <Dialog.Popup size="md">
          <Dialog.Header>
            <Dialog.Title>{choosing ? choosingTitle(choosing, applicant) : ""}</Dialog.Title>
          </Dialog.Header>
          <Dialog.Body>
            {choosing ? (
              <StageChoice
                choosing={choosing}
                applicant={applicant}
                move={record.move}
                enroll={record.enroll}
                onFail={record.fail}
                onCancel={() => ask(null)}
                onDone={(studentId) => {
                  ask(null);
                  if (studentId) onEnrolled(studentId);
                }}
              />
            ) : null}
          </Dialog.Body>
        </Dialog.Popup>
      </Dialog.Root>
    </>
  );
}
