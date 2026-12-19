import { useState } from "react";

import { Dialog, Text, Tag, useToast } from "@repo/ui";

import {
  RecordBoard,
  type BoardColumnModel,
  type MoveTarget,
} from "@/routes/_components/board/record-board";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { enrollApplicant, moveApplicant } from "../../_lib/admissions-api";
import { ENDING, STAGES, STAGE_COLORS, STAGE_LABELS, moveLabel } from "../../_lib/format";
import { type Applicant, type ApplicantStage } from "../../_lib/types";
import type { useApplicantBoard } from "../../_lib/use-applicant-board";
import { ApplicantCard } from "./applicant-card";
import { StageChoice, choosingTitle, type Choosing } from "../applicant/stage-choice";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

type Board = ReturnType<typeof useApplicantBoard>;

/** A list in words: "Applied, Declined or Withdrawn". */
function inWords(items: readonly string[]): string {
  if (items.length <= 1) return items.join("");
  return `${items.slice(0, -1).join(", ")} or ${items.at(-1)}`;
}

/**
 * The admissions pipeline as columns, one for each stage. A card is carried to the next stage, or
 * chosen from the menu on it, and the server's rules are the only rules: a move it would refuse is
 * refused here first, in its words, and one that needs an answer (the section for an offer, why it
 * ends, the number to enrol under) asks the same question the record asks.
 */
export function AdmissionsBoard({
  board,
  canEdit,
  canEnroll,
  onOpen,
  onNew,
  onEnrolled,
}: {
  board: Board;
  canEdit: boolean;
  canEnroll: boolean;
  onOpen: (id: string) => void;
  onNew: () => void;
  onEnrolled: (studentId: string) => void;
}) {
  const terms = useTerms();
  const { enqueueToast } = useToast();
  const fail = useFailureToast();
  const [asking, setAsking] = useState<{ item: Applicant; choosing: Choosing } | null>(null);

  const columns: BoardColumnModel<Applicant>[] = STAGES.map((stage) => {
    const column = board.columns[stage];
    return {
      id: stage,
      title: STAGE_LABELS[stage],
      header: (
        <>
          <Tag color={STAGE_COLORS[stage]} weight="medium">
            {STAGE_LABELS[stage]}
          </Tag>
          <Text color="tertiary">{column.total.toLocaleString("en-US")}</Text>
        </>
      ),
      count: column.total,
      items: column.items,
      hasMore: column.items.length < column.total,
      loading: column.loading,
      addable: stage === "enquiry",
    };
  });

  /** Where a card can go: the moves the server lists, and enrolling from accepted. */
  function targetsOf(item: Applicant): ApplicantStage[] {
    return [
      ...item.nextStages,
      ...(item.stage === "accepted" && canEnroll ? (["enrolled"] as const) : []),
    ];
  }

  function canDrop(item: Applicant, from: string, to: string): string | null {
    if (targetsOf(item).includes(to as ApplicantStage)) return null;
    if (to === "enrolled" && item.stage === "accepted") {
      return "Only someone who can enrol may do that.";
    }
    if (to === "enrolled") return "Enrol them once they have accepted the place.";
    const allowed = targetsOf(item).map((stage) => STAGE_LABELS[stage]);
    return allowed.length === 0
      ? `${fullName(item)} has nowhere to go from ${STAGE_LABELS[from as ApplicantStage]}.`
      : `From ${STAGE_LABELS[from as ApplicantStage]} they can go to ${inWords(allowed)}.`;
  }

  async function direct(item: Applicant, to: ApplicantStage) {
    try {
      await board.move(item, to, () => moveApplicant(item.id, to));
      enqueueToast({
        variant: "success",
        children: `${fullName(item)} moved to ${STAGE_LABELS[to]}`,
        duration: 3000,
      });
    } catch (failure) {
      fail(failure);
    }
  }

  function move(item: Applicant, _from: string, toStage: string) {
    const to = toStage as ApplicantStage;
    if (canDrop(item, item.stage, to) !== null) return;
    if (to === "offered") setAsking({ item, choosing: { kind: "offer" } });
    else if (ENDING.includes(to)) setAsking({ item, choosing: { kind: "end", to } });
    else if (to === "enrolled") setAsking({ item, choosing: { kind: "enrol" } });
    else void direct(item, to);
  }

  const targets = (item: Applicant): MoveTarget[] =>
    targetsOf(item).map((stage) => ({ id: stage, label: moveLabel(item.stage, stage) }));

  if (board.error) return <ListFallback error={board.error} noMatch="" />;

  const settled = (item: Applicant, saved: Applicant, to: ApplicantStage) => {
    board.changed(saved);
    enqueueToast({
      variant: "success",
      children: `${fullName(item)} moved to ${STAGE_LABELS[to]}`,
      duration: 3000,
    });
  };

  return (
    <>
      <RecordBoard
        label={`${terms.admissions} board`}
        columns={columns}
        itemId={(item) => item.id}
        itemName={fullName}
        content={ApplicantCard}
        onOpen={(item) => onOpen(item.id)}
        canDrop={canDrop}
        onMove={move}
        moveTargets={targets}
        movable={canEdit}
        onAdd={canEdit ? onNew : undefined}
        addLabel={() => "New enquiry"}
        onLoadMore={(id) => board.loadMore(id as ApplicantStage)}
        emptyText={(column) => `No ${lower(column.title)} applicants`}
      />
      <Dialog.Root
        open={asking !== null}
        onOpenChange={(next) => !next && setAsking(null)}
        disablePointerDismissal
      >
        <Dialog.Popup size="md">
          <Dialog.Header>
            <Dialog.Title>{asking ? choosingTitle(asking.choosing, asking.item) : ""}</Dialog.Title>
          </Dialog.Header>
          <Dialog.Body>
            {asking ? (
              <StageChoice
                choosing={asking.choosing}
                applicant={asking.item}
                move={async (to, extra) => {
                  const saved = await moveApplicant(asking.item.id, to, extra);
                  settled(asking.item, saved, to);
                }}
                enroll={async (number) => {
                  const { applicant: saved, studentId } = await enrollApplicant(
                    asking.item.id,
                    number,
                  );
                  settled(asking.item, saved, "enrolled");
                  return studentId;
                }}
                onFail={fail}
                onCancel={() => setAsking(null)}
                onDone={(studentId) => {
                  setAsking(null);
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
