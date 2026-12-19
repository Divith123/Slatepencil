import { Link } from "@/lib/nav";

import { Card, IconChevronRight, PageContent, Section, Tag, Text } from "@repo/ui";

import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { ChargeStatusTag } from "../../../_workspace/fees/_components/status-tag";
import { formatMoney, receiptLabel } from "@/lib/domain/money";
import { METHOD_LABELS, type PaymentMethod } from "../../../_workspace/fees/_lib/types";
import { formatDay } from "@/lib/time/dates";
import { PortalEmpty } from "../shell/portal-empty";
import { placeOf, type ParentFees } from "../../_lib/types";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

/** What a child owes, line by line, and the receipts for what has been paid. */
export function FeesView({ data }: { data: ParentFees }) {
  const terms = useTerms();
  const { child, currency, charges, payments } = data;
  const money = (minor: number) => formatMoney(minor, currency);
  const charged = charges.reduce((sum, charge) => sum + charge.amount - charge.discount, 0);
  const paid = charges.reduce((sum, charge) => sum + charge.paid, 0);

  return (
    <>
      <StatStrip
        stats={[
          { label: "Charged", value: money(charged) },
          { label: "Paid", value: money(paid) },
          { label: "Due", value: money(data.owed) },
          {
            label: "Overdue",
            value: money(data.overdue),
            hint: data.overdue > 0 ? "Past the due date" : "Nothing overdue",
          },
        ]}
      />
      <PageContent>
        <Section.Root>
          <Section.Header title="Fees" description={placeOf(child, terms)} />
          {charges.length === 0 ? (
            <PortalEmpty
              mascot="pirate"
              title="No fees charged"
              description={`Fees the ${lower(terms.institution.one)} charges for this child appear here.`}
            />
          ) : (
            <Card.Root width="full">
              {charges.map((charge, index) => {
                const net = charge.amount - charge.discount;
                return (
                  <Card.Content
                    key={charge.id}
                    divider={index < charges.length - 1 ? "line" : "none"}
                  >
                    <div
                      className={
                        "slatepencil-d_flex slatepencil-ai_flex-start slatepencil-jc_space-between slatepencil-gap_3"
                      }
                    >
                      <div
                        className={
                          "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_0.5"
                        }
                      >
                        <Text weight="medium">{charge.name}</Text>
                        <Text color="tertiary">{`Due ${formatDay(charge.dueDate)}`}</Text>
                        {charge.paid > 0 || charge.discount > 0 ? (
                          <Text color="tertiary">
                            {`${money(charge.paid)} paid of ${money(net)}${charge.discount > 0 ? " after a discount" : ""}`}
                          </Text>
                        ) : null}
                      </div>
                      <div
                        className={
                          "slatepencil-d_flex slatepencil-flex-sh_0 slatepencil-flex-d_column slatepencil-ai_flex-end slatepencil-gap_1"
                        }
                      >
                        <Text weight="medium">{money(charge.balance)}</Text>
                        <ChargeStatusTag status={charge.status} />
                      </div>
                    </div>
                  </Card.Content>
                );
              })}
            </Card.Root>
          )}
        </Section.Root>

        {payments.length > 0 ? (
          <Section.Root>
            <Section.Header
              title="Receipts"
              description="Open a receipt to see what it covered, or to print it."
            />
            <Card.Root width="full">
              {payments.map((payment, index) => (
                <Link
                  key={payment.id}
                  href={`/portal/receipts/${payment.id}`}
                  aria-label={`Receipt ${receiptLabel(payment.receiptNumber)}`}
                  className={"slatepencil-d_block"}
                >
                  <Card.Content
                    interaction="highlight"
                    divider={index < payments.length - 1 ? "line" : "none"}
                  >
                    <div
                      className={
                        "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_3"
                      }
                    >
                      <div
                        className={
                          "slatepencil-d_flex slatepencil-min-w_0px slatepencil-flex-d_column slatepencil-gap_0.5"
                        }
                      >
                        <div
                          className={"slatepencil-d_flex slatepencil-ai_center slatepencil-gap_2"}
                        >
                          <Text weight="medium">{receiptLabel(payment.receiptNumber)}</Text>
                          {payment.voided ? (
                            <Tag color="red" weight="medium" overflow="keep">
                              Voided
                            </Tag>
                          ) : null}
                        </div>
                        <Text color="tertiary">
                          {`${formatDay(payment.paidOn)} · ${METHOD_LABELS[payment.method as PaymentMethod] ?? payment.method}`}
                        </Text>
                      </div>
                      <div
                        className={
                          "slatepencil-d_flex slatepencil-flex-sh_0 slatepencil-ai_center slatepencil-gap_2"
                        }
                      >
                        <Text weight="medium">{money(payment.amount)}</Text>
                        <IconChevronRight />
                      </div>
                    </div>
                  </Card.Content>
                </Link>
              ))}
            </Card.Root>
          </Section.Root>
        ) : null}
      </PageContent>
    </>
  );
}
