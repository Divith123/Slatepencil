import { useEffect, useState } from "react";
import { useRouter } from "@/lib/nav";

import { parseMoney } from "@/lib/domain/money";
import { WORKFLOW_LIMITS, caseProblems, type StartableFlowDto } from "@/lib/domain/workflows";
import { Button, Dialog, Field, Input, Text, Textarea } from "@repo/ui";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { startApproval } from "@/routes/_components/workflows/approvals-api";
import { useBusy } from "@/lib/ui/busy";
import { MoneyInput } from "@/routes/_components/forms/fields/money-input";

/** Asks for approval on a flow that is switched on: what for, a few details, and the amount if the flow wants one. */
export function StartApprovalDialog({
  open,
  flows,
  currency,
  onClose,
}: {
  open: boolean;
  flows: readonly StartableFlowDto[];
  currency: string;
  onClose: () => void;
}) {
  const router = useRouter();
  const [flowId, setFlowId] = useState<string | null>(null);
  const [title, setTitle] = useState("");
  const [details, setDetails] = useState("");
  const [amount, setAmount] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const flow = flows.find((one) => one.id === flowId) ?? null;
  const worth = flow?.askAmount ? (parseMoney(amount, currency) ?? null) : null;
  const problems = flow ? caseProblems({ title, details, amount: worth }, flow.askAmount) : [];

  useEffect(() => {
    if (!open) return;
    setFlowId(flows.length === 1 ? (flows[0]?.id ?? null) : null);
    setTitle("");
    setDetails("");
    setAmount("");
    setError(null);
  }, [open, flows]);

  const start = () =>
    runBusy(async () => {
      if (!flow) return;
      setError(null);
      try {
        const started = await startApproval({
          flowId: flow.id,
          title: title.trim(),
          details: details.trim(),
          amount: worth,
        });
        router.push(`/approvals/${started.id}`);
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "The request could not be made.");
      }
    });

  return (
    <Dialog.Root open={open} onOpenChange={(next) => !next && !busy && onClose()}>
      <Dialog.Popup size="sm">
        <Dialog.Header>
          <Dialog.Title>Ask for approval</Dialog.Title>
          <Dialog.Description>
            It goes to the people the flow names, step by step. You are told when it is decided.
          </Dialog.Description>
        </Dialog.Header>
        <Dialog.Body>
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <Field.Root>
              <Field.Label htmlFor="approval-flow">What kind of approval</Field.Label>
              <OptionSelect
                id="approval-flow"
                value={flowId}
                placeholder="Choose one"
                options={flows.map((one) => ({ value: one.id, label: one.name }))}
                onChange={setFlowId}
              />
              {flow ? (
                <Field.Description>
                  {`${flow.stepNames.join(", then ")}.${flow.description ? ` ${flow.description}` : ""}`}
                </Field.Description>
              ) : null}
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="approval-title">What you are asking for</Field.Label>
              <Input
                id="approval-title"
                autoComplete="off"
                maxLength={WORKFLOW_LIMITS.title}
                value={title}
                onValueChange={setTitle}
              />
            </Field.Root>
            {flow?.askAmount ? (
              <Field.Root>
                <Field.Label htmlFor="approval-amount">Amount</Field.Label>
                <MoneyInput
                  id="approval-amount"
                  label="Amount"
                  currency={currency}
                  value={amount}
                  onValueChange={setAmount}
                />
              </Field.Root>
            ) : null}
            <Field.Root>
              <Field.Label htmlFor="approval-details">Details (optional)</Field.Label>
              <Textarea
                id="approval-details"
                resize="auto"
                maxRows={6}
                maxLength={WORKFLOW_LIMITS.details}
                value={details}
                onValueChange={setDetails}
              />
            </Field.Root>
            {error ? (
              <Text color="danger" role="alert">
                {error}
              </Text>
            ) : null}
          </div>
        </Dialog.Body>
        <Dialog.Footer>
          <Dialog.Close>Cancel</Dialog.Close>
          <Button
            variant="solid"
            color="accent"
            loading={busy}
            disabled={flow === null || problems.length > 0}
            onClick={() => void start()}
          >
            Ask
          </Button>
        </Dialog.Footer>
      </Dialog.Popup>
    </Dialog.Root>
  );
}
