import { Callout, Text } from "@repo/ui";

import type { OrderResultDto } from "@/lib/domain/canteen";

import { useMoney } from "@/lib/format/currency-context";
import { resultSentence } from "../../_lib/words";

/**
 * What came of the last order, in words for the person at the counter. A sale refused for a diet
 * is an error and names the dish and why; a declined one says what to do; a paid one says the
 * number to write on the slip and what is left in the wallet.
 */
export function OrderOutcome({ result, onClose }: { result: OrderResultDto; onClose: () => void }) {
  const money = useMoney();

  if (result.outcome === "paid") {
    return (
      <Callout
        variant="success"
        width="full"
        title={result.order ? `Order ${result.order.number} taken` : "Order taken"}
        description={
          result.balance === null ? undefined : `${money(result.balance)} is left in the wallet.`
        }
        onClose={onClose}
      />
    );
  }

  if (result.outcome === "blocked") {
    return (
      <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"}>
        <Callout
          variant="error"
          width="full"
          title="Not sold"
          description="Nothing was taken from the wallet. Take the dish off the order, or serve something else."
          onClose={onClose}
        />
        {result.blocks.map((block) => (
          <Text key={block.itemId} color="danger" role="alert">
            {block.reasons.join(" ")}
          </Text>
        ))}
      </div>
    );
  }

  return (
    <Callout
      variant="warning"
      width="full"
      title="Not taken"
      description={resultSentence(result, money)}
      onClose={onClose}
    />
  );
}
