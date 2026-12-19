import { InlineLoader } from "@/routes/_components/layout/states/logo-loader";
import { useEffect, useState } from "react";

import { Dialog, Button, ErrorState, SidePanel, Text, useToast } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { RecordPanelTopBar } from "@/routes/_components/records/layout/record-panel-top-bar";

import { useRemoval } from "@/routes/_components/records/use-removal";

import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { formatMoney } from "@/lib/domain/money";
import type { PayRunSummary } from "@/lib/domain/payroll";
import type { PayRunDetailDto } from "../../_lib/payroll-api";
import {
  approveRun,
  deleteRun,
  fetchRun,
  postRun,
  removeRunLine,
  reviewRun,
} from "../../_lib/payroll-api";
import { MONTH_NAMES, RUN_STATUS_LABELS } from "../../_lib/types";

import { RunStatusTag } from "../status-tag";

import { PayslipCard } from "../payslip-card";

import { AddLineDialog } from "../dialogs/run-dialogs";

/** The one run in full: its payslips with their rows, and the hands it still needs. */
export function RunPanel({
  runId,
  canEdit,
  currency,
  onRunChanged,
  onDeleted,
  onClose,
}: {
  runId: string;
  canEdit: boolean;
  currency: string;
  onRunChanged: (run: PayRunSummary) => void;
  onDeleted: (id: string) => void;
  onClose: () => void;
}) {
  const fail = useFailureToast();
  const { enqueueToast } = useToast();
  const [detail, setDetail] = useState<PayRunDetailDto | null>(null);
  const [loadFailed, setLoadFailed] = useState(false);
  const [loadVersion, setLoadVersion] = useState(0);
  const [adding, setAdding] = useState(false);
  const [busy, runBusy] = useBusy();
  const removal = useRemoval<PayRunDetailDto["run"]>({
    remove: (one) => deleteRun(one.id),
    onRemoved: (one) => onDeleted(one.id),
  });

  useEffect(() => {
    let current = true;
    fetchRun(runId)
      .then((loaded) => {
        if (current) setDetail(loaded);
      })
      .catch((failure) => {
        if (current) {
          setLoadFailed(true);
          fail(failure);
        }
      });
    return () => {
      current = false;
    };
  }, [runId, loadVersion, fail]);

  if (detail === null) {
    return (
      <>
        <RecordPanelTopBar chip={<Text weight="medium">Pay run</Text>} onClose={onClose} />
        <SidePanel.Body>
          {loadFailed ? (
            <ErrorState.Root>
              <ErrorState.Content>
                <ErrorState.Title>Could not load this pay run</ErrorState.Title>
                <ErrorState.Description>Try again in a moment.</ErrorState.Description>
              </ErrorState.Content>
              <Button
                onClick={() => {
                  setLoadFailed(false);
                  setLoadVersion((value) => value + 1);
                }}
              >
                Try again
              </Button>
            </ErrorState.Root>
          ) : (
            <InlineLoader />
          )}
        </SidePanel.Body>
      </>
    );
  }

  const run = detail.run;
  const draft = canEdit && run.status === "draft";

  function changed(saved: PayRunDetailDto) {
    setDetail(saved);
    onRunChanged(saved.run);
  }

  function act(action: "review" | "approve" | "post") {
    void runBusy(async () => {
      try {
        const saved =
          action === "review"
            ? await reviewRun(run.id)
            : action === "approve"
              ? await approveRun(run.id)
              : await postRun(run.id);
        changed(saved);
        enqueueToast({
          variant: "success",
          children:
            action === "post"
              ? "The run is posted and the books carry it."
              : RUN_STATUS_LABELS[saved.run.status],
          duration: 3000,
        });
      } catch (failure) {
        fail(failure);
      }
    });
  }

  function removeLine(lineId: string) {
    void runBusy(async () => {
      try {
        changed(await removeRunLine(run.id, lineId));
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <>
      <FormPanel
        title={`Pay run ${run.year}-${String(run.month).padStart(2, "0")}`}
        submitLabel={
          run.status === "draft"
            ? "Send for review"
            : run.status === "reviewed"
              ? "Approve"
              : run.status === "approved"
                ? "Post the run"
                : "Posted"
        }
        busy={busy}
        submitDisabled={!canEdit || run.status === "posted"}
        onSubmit={() => {
          if (run.status === "draft") act("review");
          else if (run.status === "reviewed") act("approve");
          else if (run.status === "approved") act("post");
        }}
        onClose={onClose}
        menu={
          draft
            ? {
                optionsLabel: "Run options",
                deleteLabel: "Throw the draft away",
                onDelete: () => removal.ask(run),
              }
            : undefined
        }
      >
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_4 slatepencil-p_3"
          }
        >
          <div className={"slatepencil-d_flex slatepencil-gap_3 slatepencil-ai_center"}>
            <RunStatusTag status={run.status} />
            <Text color="tertiary">
              {`${run.people} ${run.people === 1 ? "person" : "people"} · gross ${formatMoney(run.gross, currency)} · held back ${formatMoney(run.deductions, currency)} · net ${formatMoney(run.net, currency)}`}
            </Text>
          </div>
          {detail.payslips.length === 0 ? (
            <Text color="tertiary">Nobody in this run has a salary on file.</Text>
          ) : (
            detail.payslips.map((slip) => (
              <PayslipCard
                key={slip.id}
                slip={slip}
                title={slip.staffName}
                currency={currency}
                busy={busy}
                onRemoveLine={draft ? removeLine : undefined}
              />
            ))
          )}
          {draft ? (
            <div>
              <Button size="sm" variant="ghost" onClick={() => setAdding(true)}>
                Add a line
              </Button>
            </div>
          ) : null}
        </div>

        <Dialog.Presence>
          {adding ? (
            <AddLineDialog
              key="AddLineDialog"
              runId={run.id}
              payslips={detail.payslips}
              currency={currency}
              busy={busy}
              onSaved={(saved) => {
                changed(saved);
                setAdding(false);
              }}
              onClose={() => setAdding(false)}
            />
          ) : null}
        </Dialog.Presence>
      </FormPanel>
      <ConfirmDialog
        {...removal.dialog(
          "Delete this draft pay run?",
          (one) =>
            `The draft for ${MONTH_NAMES[one.month]} ${one.year} and its payslips will be deleted.`,
          "Delete draft",
        )}
      />
    </>
  );
}
