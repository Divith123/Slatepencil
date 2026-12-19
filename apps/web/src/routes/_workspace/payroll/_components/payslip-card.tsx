import { Card, LightButton, Text } from "@repo/ui";

import { formatMoney } from "@/lib/domain/money";
import type { Payslip } from "@/lib/domain/payroll";

export function PayslipCard({
  slip,
  title,
  currency,
  busy = false,
  onRemoveLine,
}: {
  slip: Payslip;
  title: string;
  currency: string;
  busy?: boolean;
  onRemoveLine?: (id: string) => void;
}) {
  return (
    <Card.Root width="full">
      <Card.Header>
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-gap_2 slatepencil-jc_space-between"
          }
        >
          <Text weight="medium">{title}</Text>
          <Text weight="medium">{`Net ${formatMoney(slip.net, currency)}`}</Text>
        </div>
      </Card.Header>
      <Card.Content>
        <div
          className={
            "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-fv-num_tabular-nums"
          }
        >
          {slip.lines.map((line) => (
            <div
              key={line.id}
              className={
                "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3"
              }
            >
              <div className={"slatepencil-min-w_0px slatepencil-flex_1"}>
                <Text color="secondary">{line.label}</Text>
                {line.addedByName ? (
                  <Text size="sm" color="tertiary">{`Added by ${line.addedByName}`}</Text>
                ) : null}
              </div>
              <Text
                color={line.kind === "deduction" ? "danger" : "primary"}
              >{`${line.kind === "deduction" ? "−" : "+"} ${formatMoney(line.amount, currency)}`}</Text>
              {onRemoveLine && line.addedByName ? (
                <LightButton
                  disabled={busy}
                  aria-label={`Remove ${line.label} from ${title}`}
                  onClick={() => onRemoveLine(line.id)}
                >
                  Remove
                </LightButton>
              ) : null}
            </div>
          ))}
        </div>
      </Card.Content>
    </Card.Root>
  );
}
