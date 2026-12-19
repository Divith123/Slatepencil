import { useCallback, useEffect, useState } from "react";

import { Field, Input, SegmentedControl, Text } from "@repo/ui";

import { FormPanel } from "@/routes/_components/forms/frames/form-panel";
import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { useBusy } from "@/lib/ui/busy";
import { fetchBooks, fetchBorrowers, fetchRules, issueLoan } from "../../_lib/library-api";
import type { Book, Borrower, LibraryRules, Loan } from "../../_lib/types";
import { useTerms } from "@/lib/institution/terms-context";
import { useLookup } from "@/lib/lists/lookup";

type Kind = "student" | "staff";

const NONE: Borrower[] = [];

/** Who is being handed a copy: the book from the shelf, and the student or staff member taking it. */
export function IssueLoanPanel({
  onIssued,
  onClose,
}: {
  onIssued: (loan: Loan) => void;
  onClose: () => void;
}) {
  const terms = useTerms();
  const [books, setBooks] = useState<Book[]>([]);
  const [rules, setRules] = useState<LibraryRules | null>(null);
  const [bookId, setBookId] = useState<string | null>(null);
  const [kind, setKind] = useState<Kind>("student");
  const [search, setSearch] = useState("");
  const lookupBorrowers = useCallback(
    (text: string, signal: AbortSignal) => fetchBorrowers(kind, text, signal),
    [kind],
  );
  const people = useLookup(search, lookupBorrowers, NONE);
  const [personId, setPersonId] = useState<string | null>(null);
  const [busy, runBusy] = useBusy();
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let current = true;
    fetchBooks({ q: "", category: "" }, 0)
      .then((page) => {
        if (current) setBooks(page.items.filter((one) => one.copiesAvailable > 0));
      })
      .catch(() => undefined);
    fetchRules()
      .then((loaded) => {
        if (current) setRules(loaded);
      })
      .catch(() => undefined);
    return () => {
      current = false;
    };
  }, []);

  async function save() {
    if (!bookId || !personId) return;
    await runBusy(async () => {
      setError(null);
      try {
        const loan = await issueLoan(
          bookId,
          kind === "student" ? { studentId: personId } : { staffId: personId },
        );
        onIssued(loan);
        onClose();
      } catch (failure) {
        setError(failure instanceof Error ? failure.message : "That copy could not be issued.");
      }
    });
  }

  function changeKind(next: string) {
    setKind(next === "staff" ? "staff" : "student");
    setPersonId(null);
    setSearch("");
  }

  const chosen = books.find((one) => one.id === bookId);

  return (
    <FormPanel
      title="Issue a copy"
      submitLabel="Issue"
      busy={busy}
      submitDisabled={bookId === null || personId === null}
      error={error}
      onSubmit={() => void save()}
      onClose={onClose}
    >
      <div
        className={"slatepencil-d_flex slatepencil-flex-d_column slatepencil-gap_3 slatepencil-p_3"}
      >
        <OptionSelect
          label="Book"
          value={bookId}
          placeholder="Choose a book"
          options={books.map((one) => ({
            value: one.id,
            label: `${one.title} (${one.copiesAvailable} free)`,
          }))}
          onChange={setBookId}
        />
        <SegmentedControl
          aria-label="Lend to"
          value={kind}
          onValueChange={(next) => changeKind(String(next))}
          options={[
            { value: "student", label: terms.person.one },
            { value: "staff", label: "Staff" },
          ]}
        />
        <Field.Root>
          <Field.Label htmlFor="borrower-search">Find by name or number</Field.Label>
          <Input id="borrower-search" value={search} onValueChange={setSearch} maxLength={80} />
        </Field.Root>
        <OptionSelect
          label="Person"
          value={personId}
          placeholder="Choose a person"
          options={people.map((one) => ({
            value: one.id,
            label: one.detail ? `${one.name} (${one.detail})` : one.name,
          }))}
          onChange={setPersonId}
        />
        {chosen && rules ? (
          <Text color="tertiary">
            {`Due back ${rules.loanDays} days from today. ${chosen.copiesAvailable - 1} ${chosen.copiesAvailable - 1 === 1 ? "copy" : "copies"} will stay on the shelf.`}
          </Text>
        ) : null}
      </div>
    </FormPanel>
  );
}
