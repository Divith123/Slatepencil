import { useState } from "react";

import { Button, Field, Input, PageContent, Section, Text, useToast } from "@repo/ui";

import { parseMoney, toInputValue } from "@/lib/domain/money";
import { useBusy } from "@/lib/ui/busy";
import { useFailureToast } from "@/lib/ui/failure-toast";
import { saveRules } from "../_lib/library-api";
import type { LibraryRules } from "../_lib/types";
import { withArticle } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

const whole = (text: string) => (/^\d{1,4}$/.test(text.trim()) ? Number(text) : null);

/** How the library lends. Until someone saves it, the defaults of the institution's type apply. */
export function RulesView({
  initial,
  currency,
  canWrite,
}: {
  initial: LibraryRules;
  currency: string;
  canWrite: boolean;
}) {
  const terms = useTerms();
  const fail = useFailureToast();
  const { enqueueToast } = useToast();
  const [saved, setSaved] = useState(initial);
  const [days, setDays] = useState(String(initial.loanDays));
  const [fine, setFine] = useState(toInputValue(initial.finePerDay, currency));
  const [books, setBooks] = useState(String(initial.maxLoans));
  const [renewals, setRenewals] = useState(String(initial.maxRenewals));
  const [busy, runBusy] = useBusy();

  const loanDays = whole(days);
  const finePerDay = parseMoney(fine, currency);
  const maxLoans = whole(books);
  const maxRenewals = whole(renewals);
  const next =
    loanDays !== null &&
    loanDays >= 1 &&
    loanDays <= 180 &&
    finePerDay !== null &&
    maxLoans !== null &&
    maxLoans >= 1 &&
    maxLoans <= 50 &&
    maxRenewals !== null &&
    maxRenewals <= 10
      ? { loanDays, finePerDay, maxLoans, maxRenewals }
      : null;
  const changed =
    next !== null &&
    (next.loanDays !== saved.loanDays ||
      next.finePerDay !== saved.finePerDay ||
      next.maxLoans !== saved.maxLoans ||
      next.maxRenewals !== saved.maxRenewals);

  async function save() {
    if (!next) return;
    await runBusy(async () => {
      try {
        const result = await saveRules(next);
        setSaved(result);
        enqueueToast({ variant: "success", children: "Lending rules saved.", duration: 3000 });
      } catch (failure) {
        fail(failure);
      }
    });
  }

  return (
    <div className={"slatepencil-min-h_0px slatepencil-flex_1 slatepencil-ov-y_auto"}>
      <PageContent>
        <Section.Root>
          <Section.Header
            title="How the library lends"
            description={
              saved.custom
                ? "These rules apply to every loan from now on. Loans already out keep the due date they were given."
                : "These are the usual rules for this kind of institution. Change them to match yours."
            }
          />
          <div className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3"}>
            <Field.Root>
              <Field.Label htmlFor="rule-days">Days a book may stay out</Field.Label>
              <Input
                id="rule-days"
                inputMode="numeric"
                value={days}
                onValueChange={setDays}
                maxLength={3}
                readOnly={!canWrite}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="rule-books">Books one person may hold</Field.Label>
              <Input
                id="rule-books"
                inputMode="numeric"
                value={books}
                onValueChange={setBooks}
                maxLength={2}
                readOnly={!canWrite}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="rule-renewals">Times a loan may be renewed</Field.Label>
              <Input
                id="rule-renewals"
                inputMode="numeric"
                value={renewals}
                onValueChange={setRenewals}
                maxLength={2}
                readOnly={!canWrite}
              />
            </Field.Root>
            <Field.Root>
              <Field.Label htmlFor="rule-fine">Fine for each late day</Field.Label>
              <Input
                id="rule-fine"
                inputMode="decimal"
                value={fine}
                onValueChange={setFine}
                readOnly={!canWrite}
              />
            </Field.Root>
            <Text color="tertiary">
              {`A fine for ${withArticle(terms.person.one)} is added to their fees when the book comes back, so it is collected and receipted with the rest.`}
            </Text>
            {canWrite ? (
              <div className={"slatepencil-d_flex slatepencil-jc_flex-end"}>
                <Button
                  variant="solid"
                  color="accent"
                  loading={busy}
                  disabled={!changed}
                  onClick={() => void save()}
                >
                  Save rules
                </Button>
              </div>
            ) : null}
          </div>
        </Section.Root>
      </PageContent>
    </div>
  );
}
