import { useState } from "react";

import { useFailureToast } from "@/lib/ui/failure-toast";
import {
  addTerm,
  closeYear,
  deleteTerm,
  fetchYear,
  makeCurrent,
  reopenYear,
  updateTerm,
  updateYear,
} from "./academic-api";
import type { TermInput, YearDetail, YearInput } from "./types";

/**
 * One academic year as its page shows it: loaded, with every change that can be made to it. The
 * year is read again after each change, since a change to one thing (closing, a term) can show
 * in several places. The server decides what is allowed and says so in words.
 */
export function useYear(initial: YearDetail) {
  const [year, setYear] = useState(initial);
  const fail = useFailureToast();

  async function then<T>(action: Promise<T>): Promise<T> {
    const result = await action;
    setYear(await fetchYear(initial.id));
    return result;
  }

  return {
    year,
    fail,
    change: (input: YearInput) => then(updateYear(year.id, input)).then(() => undefined),
    makeCurrent: () => then(makeCurrent(year.id)).then(() => undefined),
    close: () => then(closeYear(year.id)).then(() => undefined),
    reopen: (reason: string) => then(reopenYear(year.id, reason)).then(() => undefined),
    addTerm: (input: TermInput) => then(addTerm(year.id, input)).then(() => undefined),
    changeTerm: (termId: string, input: TermInput) =>
      then(updateTerm(year.id, termId, input)).then(() => undefined),
    removeTerms: (termIds: readonly string[]) =>
      then(Promise.all(termIds.map((termId) => deleteTerm(year.id, termId)))).then(() => undefined),
  };
}

export type YearRecord = ReturnType<typeof useYear>;
