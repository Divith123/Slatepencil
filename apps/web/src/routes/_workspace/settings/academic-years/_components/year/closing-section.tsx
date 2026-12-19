import { useEffect, useState } from "react";

import { Button, DetailSection, Input, Tag, Text } from "@repo/ui";

import { ConfirmDialog } from "@/routes/_components/dialogs/confirm-dialog";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { PanelPlaceholder } from "@/routes/_components/records/layout/panel-placeholder";
import { relativeTime } from "@/lib/time/dates";
import { lower } from "@/lib/institution/terms";
import { usePhrase, useTerms } from "@/lib/institution/terms-context";
import { fetchClosure } from "../../_lib/academic-api";
import { isLocked, type ClosureReport } from "../../_lib/types";
import type { YearRecord } from "../../_lib/use-year";
import { useBusy } from "@/lib/ui/busy";

const ACTION_WORDS = {
  created: "Added",
  made_current: "Started",
  closed: "Closed",
  reopened: "Reopened",
  archived: "Archived",
  restored: "Restored",
} as const;

/**
 * Closing a year locks its exams, marks and report cards, and reopening unlocks them again with a
 * reason that is kept. The checklist says what is still open, and what is only worth doing first.
 */
export function ClosingSection({ record }: { record: YearRecord }) {
  const terms = useTerms();
  const say = usePhrase();
  const { year, fail } = record;
  const [report, setReport] = useState<ClosureReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [asking, setAsking] = useState<"close" | "reopen" | null>(null);
  const [reason, setReason] = useState("");
  const [busy, runBusy] = useBusy();
  const one = lower(terms.academicYear.one);
  const locked = isLocked(year);

  useEffect(() => {
    let current = true;
    fetchClosure(year.id)
      .then((loaded) => {
        if (current) setReport(loaded);
      })
      .catch((failure: unknown) => {
        if (current)
          setError(
            failure instanceof Error ? failure.message : "The checklist could not be loaded.",
          );
      });
    return () => {
      current = false;
    };
    // Read again after each change, which replaces `year`.
  }, [year]);

  async function confirm() {
    await runBusy(async () => {
      try {
        if (asking === "close") await record.close();
        else await record.reopen(reason);
        setAsking(null);
        setReason("");
      } catch (failure) {
        fail(failure);
      }
    });
  }

  if (error) return <ListMessage tone="danger">{error}</ListMessage>;
  if (!report) return <PanelPlaceholder error={null} />;

  return (
    <div
      className={
        "slatepencil-d_flex slatepencil-min-h_0px slatepencil-flex_1 slatepencil-flex-d_column slatepencil-ov-y_auto"
      }
    >
      <DetailSection title="Before closing">
        <ul
          className={
            "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_0 slatepencil-px_3"
          }
        >
          {report.items.map((item) => (
            <li
              key={item.id}
              className={
                "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_3"
              }
            >
              <div className={"slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"}>
                <Text weight="medium">{item.label}</Text>
                <Text color="tertiary">{item.detail}</Text>
              </div>
              <Tag
                color={item.ok ? "green" : item.severity === "blocker" ? "red" : "amber"}
                weight="medium"
                overflow="keep"
              >
                {item.ok ? "Done" : item.severity === "blocker" ? "Needed" : "Worth doing"}
              </Tag>
            </li>
          ))}
        </ul>
        <div className={"slatepencil-px_3 slatepencil-pt_3"}>
          {locked ? (
            <Button onClick={() => setAsking("reopen")}>Reopen this {one}</Button>
          ) : year.status === "completed" || year.status === "archived" ? null : (
            <Button
              variant="solid"
              color="accent"
              disabled={!report.canClose}
              onClick={() => setAsking("close")}
            >
              Close this {one}
            </Button>
          )}
          {!locked && !report.canClose && year.status !== "completed" ? (
            <Text color="tertiary">Finish what is marked Needed to close it.</Text>
          ) : null}
        </div>
      </DetailSection>
      <DetailSection title="History" count={year.activity.length}>
        <ul
          className={
            "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_0 slatepencil-px_3"
          }
        >
          {year.activity.map((entry) => (
            <li key={entry.id} className={"slatepencil-d_flex slatepencil-flex-d_column"}>
              <Text weight="medium">
                {ACTION_WORDS[entry.action]} · {entry.actorName || "Slatepencil"}
              </Text>
              <Text color="tertiary">
                {relativeTime(entry.createdAt)}
                {entry.reason ? ` · ${entry.reason}` : ""}
              </Text>
            </li>
          ))}
        </ul>
      </DetailSection>
      <ConfirmDialog
        open={asking !== null}
        title={asking === "close" ? `Close ${year.name}?` : `Reopen ${year.name}?`}
        body={
          asking === "close" ? (
            say(
              "Its {exam.many}, marks and {reportCard.many} can no longer be changed unless it is reopened.",
            )
          ) : (
            <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
              <Text color="secondary">
                {say(
                  "Say why, so it is on record. Its {exam.many} and {reportCard.many} can then be corrected; who sat each {exam} does not change.",
                )}
              </Text>
              <Input
                aria-label="Why it is being reopened"
                value={reason}
                onValueChange={setReason}
                maxLength={240}
                autoComplete="off"
              />
            </div>
          )
        }
        confirmLabel={asking === "close" ? "Close" : "Reopen"}
        busy={busy}
        confirmDisabled={asking === "reopen" && reason.trim() === ""}
        onCancel={() => setAsking(null)}
        onConfirm={() => void confirm()}
      />
    </div>
  );
}
