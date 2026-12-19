import { useState } from "react";

import { parseMoney } from "@/lib/domain/money";
import type { FlowInput, SimulationDto } from "@/lib/domain/workflows";
import { Button, Field, IconSend, Section, Text } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { tryFlow } from "../_lib/workflows-api";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";
import type { Member } from "@/lib/directory/members";

/**
 * Tries the flow as it stands on screen, saved or not: who would be asked at each step for a request
 * of an amount from a person, and what would stop it. Nothing is written, no one is emailed, and no
 * request is made.
 */
export function SimulatePanel({
  flowId,
  draft,
  members,
  me,
  currency,
}: {
  flowId: string;
  draft: FlowInput;
  members: readonly Member[];
  /** The member trying it, who is the person asking unless another is chosen. */
  me: string;
  currency: string;
}) {
  const fail = useFailureToast();
  const [busy, runBusy] = useBusy();
  const [requester, setRequester] = useState<string | null>(me);
  const [amount, setAmount] = useState("");
  const [result, setResult] = useState<SimulationDto | null>(null);

  const run = () =>
    runBusy(async () => {
      try {
        setResult(
          await tryFlow({
            flowId,
            flow: draft,
            amount: draft.askAmount ? (parseMoney(amount, currency) ?? 0) : null,
            requesterId: requester ?? me,
          }),
        );
      } catch (failure) {
        fail(failure);
      }
    });

  return (
    <Section.Root>
      <Section.Header
        title="Try it"
        description="See where a request would go before anyone can start one. Nothing is sent and nothing is saved."
      />
      <div
        className={
          "slatepencil-d_flex slatepencil-flex-wrap_wrap slatepencil-ai_flex-end slatepencil-gap_3"
        }
      >
        <Field.Root>
          <Field.Label htmlFor="try-requester">Who asks</Field.Label>
          <div className={"slatepencil-w_240px"}>
            <OptionSelect
              id="try-requester"
              value={requester}
              options={members.map((one) => ({ value: one.id, label: one.name }))}
              onChange={setRequester}
            />
          </div>
        </Field.Root>
        {draft.askAmount ? (
          <Field.Root>
            <Field.Label htmlFor="try-amount">Amount</Field.Label>
            <MoneyInput
              id="try-amount"
              label="Amount to try"
              currency={currency}
              value={amount}
              onValueChange={setAmount}
            />
          </Field.Root>
        ) : null}
        <Button
          variant="outline"
          loading={busy}
          startIcon={<IconSend size="var(--t-icon-size-md)" />}
          onClick={() => void run()}
        >
          Try it
        </Button>
      </div>
      {result ? (
        <div
          aria-live="polite"
          className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}
        >
          {result.problems.length > 0 ? (
            <ul className={"slatepencil-m_0 slatepencil-ps_5"} aria-label="What would stop it">
              {result.problems.map((problem) => (
                <li key={problem}>
                  <Text color="danger">{problem}</Text>
                </li>
              ))}
            </ul>
          ) : (
            <Text color="secondary">It would run.</Text>
          )}
          <ol
            className={
              "slatepencil-m_0 slatepencil-ps_5 slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_2"
            }
          >
            {result.steps.map((one) => (
              <li key={one.step}>
                <Text weight="medium">{`${one.name}: `}</Text>
                <Text render={<span />} color="secondary">
                  {one.approvers.length === 0
                    ? "nobody"
                    : one.approvers.map((who) => who.name).join(", ")}
                </Text>
              </li>
            ))}
          </ol>
          {result.escalation ? (
            <Text color="secondary">
              {`A step that waits ${result.escalation.afterHours} hours goes to ${
                result.escalation.to.length === 0
                  ? "nobody"
                  : result.escalation.to.map((who) => who.name).join(", ")
              }, up to ${result.escalation.limit} times, then is left for an administrator.`}
            </Text>
          ) : (
            <Text color="secondary">A waiting step is never escalated.</Text>
          )}
        </div>
      ) : null}
    </Section.Root>
  );
}
