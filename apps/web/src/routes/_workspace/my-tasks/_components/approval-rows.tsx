import { Link } from "@/lib/nav";
import { useState } from "react";

import { formatMoney } from "@/lib/domain/money";
import type { CaseDto, StartableFlowDto } from "@/lib/domain/workflows";
import { Button, IconPlus, Section, Tag, Text } from "@repo/ui";

import { CaseStateTag, stepLine } from "@/routes/_components/workflows/case-state";
import { relativeTime } from "@/lib/time/dates";
import { StartApprovalDialog } from "./start-approval-dialog";

function Rows({ cases, currency }: { cases: readonly CaseDto[]; currency: string }) {
  return (
    <ul
      className={
        "slatepencil-m_0 slatepencil-d_flex slatepencil-li-t_none slatepencil-flex-d_column slatepencil-p_0"
      }
    >
      {cases.map((one) => (
        <li
          key={one.id}
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1 slatepencil-py_1.5 slatepencil-px_1"
          }
        >
          <Button variant="link" render={<Link href={`/approvals/${one.id}`} />}>
            {one.title}
          </Button>
          <div
            className={
              "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_center slatepencil-gap_2"
            }
          >
            <CaseStateTag state={one.state} stalled={one.stalled} />
            {one.escalations > 0 && one.state === "pending" ? (
              <Tag color="red" weight="medium" overflow="keep">
                Escalated
              </Tag>
            ) : null}
            <Text color="tertiary">
              {[
                one.flowName,
                one.requestedBy.name,
                one.amount !== null ? formatMoney(one.amount, currency) : null,
                stepLine(one) || null,
                one.state === "pending" ? `waiting ${relativeTime(one.stepStartedAt)}` : null,
              ]
                .filter(Boolean)
                .join(" · ")}
            </Text>
          </div>
        </li>
      ))}
    </ul>
  );
}

/**
 * Approvals in My tasks: what waits for this person to decide, what they asked for that is still
 * open, and a way to ask for something.
 */
export function ApprovalRows({
  waiting,
  mine,
  flows,
  currency,
}: {
  waiting: readonly CaseDto[];
  mine: readonly CaseDto[];
  flows: readonly StartableFlowDto[];
  currency: string;
}) {
  const [asking, setAsking] = useState(false);
  const open = mine.filter((one) => one.state === "pending");
  if (waiting.length === 0 && mine.length === 0 && flows.length === 0) return null;

  return (
    <>
      {waiting.length > 0 ? (
        <Section.Root>
          <Section.Header
            title="Approvals waiting on you"
            adornment={<Text color="tertiary">{waiting.length}</Text>}
          />
          <Rows cases={waiting} currency={currency} />
        </Section.Root>
      ) : null}
      {mine.length > 0 || flows.length > 0 ? (
        <Section.Root>
          <Section.Header
            title="Your requests for approval"
            adornment={
              flows.length > 0 ? (
                <Button
                  variant="outline"
                  startIcon={<IconPlus size="var(--t-icon-size-md)" />}
                  onClick={() => setAsking(true)}
                >
                  Ask for approval
                </Button>
              ) : undefined
            }
          />
          {mine.length === 0 ? (
            <Text color="secondary">You have not asked for anything yet.</Text>
          ) : (
            <Rows cases={open.length > 0 ? open : mine.slice(0, 5)} currency={currency} />
          )}
        </Section.Root>
      ) : null}
      <StartApprovalDialog
        open={asking}
        flows={flows}
        currency={currency}
        onClose={() => setAsking(false)}
      />
    </>
  );
}
