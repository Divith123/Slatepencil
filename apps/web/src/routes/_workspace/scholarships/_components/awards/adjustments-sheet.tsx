import { formatMoney } from "@/lib/domain/money";
import type { AdjustmentDto, AwardStatus } from "@/lib/domain/scholarships";
import { Table, Tag, Text } from "@repo/ui";

import { useFormatDate } from "@/lib/time/date-format-context";
import { relativeTime } from "@/lib/time/dates";
import { useCurrency } from "@/lib/format/currency-context";

const COLUMNS = "minmax(0, 1fr) 140px";

const stack =
  "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-start slatepencil-gap_0.5";

/** The fee lines an award took money off, what it took, and which of them it has since let go of. */
export function AdjustmentsSheet({
  adjustments,
  status,
}: {
  adjustments: readonly AdjustmentDto[];
  status: AwardStatus;
}) {
  const currency = useCurrency();
  const formatDate = useFormatDate();

  if (adjustments.length === 0) {
    return (
      <div className={"slatepencil-p_6 mdDown:slatepencil-p_4"}>
        <Text color="secondary">
          {status === "pending"
            ? "Nothing is taken off until it is approved."
            : status === "approved"
              ? "No fee falls in the days it covers yet. It applies to each one as it is raised."
              : "It never took anything off a fee."}
        </Text>
      </div>
    );
  }
  return (
    <div className={"slatepencil-ov-y_auto slatepencil-p_6 mdDown:slatepencil-p_4"}>
      <Table.Root>
        <Table.Row columns={COLUMNS}>
          <Table.Header>Fee</Table.Header>
          <Table.Header align="right">Taken off</Table.Header>
        </Table.Row>
        <Table.Body>
          {adjustments.map((one) => (
            <Table.Row key={one.id} columns={COLUMNS}>
              <Table.Cell tone="primary">
                <span className={stack}>
                  {one.chargeName}
                  <Text color="tertiary">{`Falls due ${formatDate(one.chargeDueDate)}`}</Text>
                  {one.reversedAt === null ? null : (
                    <Text color="tertiary">{`Put back ${relativeTime(one.reversedAt)}. ${one.reversedFor}`}</Text>
                  )}
                </span>
              </Table.Cell>
              <Table.Cell tone="primary" align="right">
                <span
                  className={
                    "slatepencil-d_flex slatepencil-flex-d_column slatepencil-ai_flex-end slatepencil-gap_0.5"
                  }
                >
                  {formatMoney(one.amount, currency)}
                  <Tag color={one.reversedAt === null ? "green" : "gray"} weight="medium">
                    {one.reversedAt === null ? "Taken off" : "Put back"}
                  </Tag>
                </span>
              </Table.Cell>
            </Table.Row>
          ))}
        </Table.Body>
      </Table.Root>
    </div>
  );
}
