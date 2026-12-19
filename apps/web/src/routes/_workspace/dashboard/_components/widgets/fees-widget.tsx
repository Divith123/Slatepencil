import {
  IconAlertTriangle,
  IconBankCard,
  IconCash,
  IconSquareRoundedCheck,
  MetricRow,
  ProgressBar,
  Text,
} from "@repo/ui";
import { formatMoney } from "@/lib/domain/money";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

import type { FeeSummary } from "../../_lib/load";
import { WidgetCard } from "../widget-card";

/**
 * Fees at a glance: what has been charged, what has come in, and what is still owed, with the
 * collection rate as the bar. Nothing charged yet reads as a prompt to set the structure up,
 * not as a wall of zeros.
 */
export function FeesWidget({ summary }: { summary: FeeSummary | null }) {
  const terms = useTerms();

  if (!summary || summary.charged === 0) {
    return (
      <WidgetCard title="Fees" icon={IconBankCard}>
        <EmptyList
          mascot="pirate"
          width={220}
          title="Nothing charged yet"
          description={`Set what each ${lower(terms.group.one)} pays, then charge the ${lower(terms.person.many)}.`}
          actions={[{ label: "Set up fees", href: "/fees/structure" }]}
        />
      </WidgetCard>
    );
  }

  const currency = summary.currency;
  const collectedPercent =
    summary.charged > 0 ? Math.round((summary.collected / summary.charged) * 100) : 0;

  return (
    <WidgetCard title="Fees" icon={IconBankCard} action={{ label: "Open fees", href: "/fees" }}>
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_0.5"}>
          <Text size="sm" color="tertiary">
            Collected
          </Text>
          <Text size="xl" weight="semi-bold">
            {formatMoney(summary.collected, currency)}
          </Text>
          <Text size="sm" color="tertiary">
            of {formatMoney(summary.charged, currency)} charged
          </Text>
        </div>
        <ProgressBar
          value={collectedPercent}
          size="sm"
          shape="rounded"
          barColor="var(--t-accent-accent9)"
          backgroundColor="var(--t-background-tertiary)"
          ariaLabel="Fees collected"
        />
        <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_1"}>
          <MetricRow startIcon={<IconCash size={14} />} value={formatMoney(summary.due, currency)}>
            Still due
          </MetricRow>
          <MetricRow
            startIcon={<IconAlertTriangle size={14} />}
            value={formatMoney(summary.overdue, currency)}
          >
            Overdue
          </MetricRow>
          <MetricRow startIcon={<IconSquareRoundedCheck size={14} />} value={summary.studentsOwing}>
            {`${summary.studentsOwing === 1 ? terms.person.one : terms.person.many} owing`}
          </MetricRow>
          <MetricRow
            startIcon={<IconBankCard size={14} />}
            value={formatMoney(summary.collectedToday, currency)}
          >
            Taken today
          </MetricRow>
        </div>
      </div>
    </WidgetCard>
  );
}
