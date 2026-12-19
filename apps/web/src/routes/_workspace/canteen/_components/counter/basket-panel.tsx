import { Button, Heading, Text } from "@repo/ui";

import type { PricedOrder } from "@/lib/domain/canteen";

import { useMoney } from "@/lib/format/currency-context";

/**
 * What is about to be sold, line by line, and what it comes to. A portion a meal plan has paid
 * for is shown as free, so the person at the counter is not surprised by the total either way.
 */
export function BasketPanel({
  priced,
  busy,
  canPay,
  onPay,
  onClear,
}: {
  priced: PricedOrder;
  busy: boolean;
  canPay: boolean;
  onPay: () => void;
  onClear: () => void;
}) {
  const money = useMoney();
  const empty = priced.lines.length === 0;

  return (
    <section
      aria-label="Order"
      className={
        "slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2 slatepencil-p_3 slatepencil-bd-w_default slatepencil-border-style_solid slatepencil-bd-c_border.color.light slatepencil-bdr_md"
      }
    >
      <Heading level={3} size="sm">
        Order
      </Heading>
      {empty ? (
        <Text color="tertiary">Add dishes from the menu.</Text>
      ) : (
        <ul className={"slatepencil-li-s_none slatepencil-m_0 slatepencil-p_0"}>
          {priced.lines.map((line) => (
            <li
              key={line.itemId}
              className={
                "slatepencil-d_flex slatepencil-jc_space-between slatepencil-gap_2 slatepencil-py_1"
              }
            >
              <Text>{`${line.qty} × ${line.name}`}</Text>
              <Text color={line.lineTotal === 0 ? "tertiary" : "primary"}>
                {line.lineTotal === 0 ? "Paid by plan" : money(line.lineTotal)}
              </Text>
            </li>
          ))}
        </ul>
      )}
      <div
        className={
          "slatepencil-d_flex slatepencil-ai_center slatepencil-jc_space-between slatepencil-gap_2 slatepencil-pt_2 slatepencil-bd-t-w_default slatepencil-border-top-style_solid slatepencil-bd-c_border.color.light"
        }
      >
        <Text weight="medium">Total</Text>
        <Heading level={3} size="md">
          {money(priced.total)}
        </Heading>
      </div>
      <div className={"slatepencil-d_flex slatepencil-gap_2"}>
        <Button
          variant="solid"
          color="accent"
          loading={busy}
          disabled={empty || !canPay}
          onClick={onPay}
        >
          {empty ? "Take payment" : `Take ${money(priced.total)} from the wallet`}
        </Button>
        <Button disabled={empty || busy} onClick={onClear}>
          Clear
        </Button>
      </div>
    </section>
  );
}
