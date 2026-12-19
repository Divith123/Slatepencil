import { Link } from "@/lib/nav";

import { Avatar, Button, Card, Heading, MetricRow, Tag, Text } from "@repo/ui";

import { PercentTag } from "../../../_workspace/attendance/_components/status-tags";
import { formatMoney } from "@/lib/domain/money";
import { useTerms } from "@/lib/institution/terms-context";
import { placeOf, type ChildCard } from "../../_lib/types";

const SECTIONS = [
  { id: "attendance", label: "Attendance" },
  { id: "fees", label: "Fees" },
  { id: "timetable", label: "Timetable" },
] as const;

/** A child at a glance: where they are, how this month has gone and what is owed. */
export function ChildSummary({ child, currency }: { child: ChildCard; currency: string }) {
  const { attendance, fees } = child;
  const terms = useTerms();

  return (
    <Card.Root width="full">
      <Card.Content>
        <div className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_3"}>
          <Avatar colorSeed={child.id} name={child.name} shape="circle" size="lg" />
          <div className={"slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column"}>
            <Heading level={3} size="md">
              {child.name}
            </Heading>
            <Text color="tertiary">{placeOf(child, terms)}</Text>
          </div>
        </div>
      </Card.Content>
      <Card.Content divider="line">
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
          <MetricRow
            value={
              attendance.percent === null ? (
                <Text color="tertiary">Nothing marked yet</Text>
              ) : (
                <PercentTag percent={attendance.percent} />
              )
            }
          >
            Attendance this month
          </MetricRow>
          <MetricRow
            value={
              fees.owed === 0 ? (
                <Tag color="green" weight="medium" overflow="keep">
                  Nothing due
                </Tag>
              ) : (
                <Text weight="medium">{formatMoney(fees.owed, currency)}</Text>
              )
            }
          >
            Fees due
          </MetricRow>
          {fees.overdue > 0 ? (
            <MetricRow
              value={
                <Tag color="red" weight="medium" overflow="keep">
                  {formatMoney(fees.overdue, currency)}
                </Tag>
              }
            >
              Overdue
            </MetricRow>
          ) : null}
        </div>
      </Card.Content>
      <Card.Footer divider="line">
        <div className={"slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2"}>
          {SECTIONS.map((section) => (
            <Button
              key={section.id}
              size="sm"
              render={<Link href={`/portal/children/${child.id}/${section.id}`} />}
            >
              {section.label}
            </Button>
          ))}
        </div>
      </Card.Footer>
    </Card.Root>
  );
}
