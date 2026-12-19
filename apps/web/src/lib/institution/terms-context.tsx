import { createContext, use, useCallback, type ReactNode } from "react";

import { phrase, termsFor, type Terms } from "./terms";

const TermsContext = createContext<Terms>(termsFor({}));

/** Tells everything below the words this institution uses, so a college says "programmes" where a school says "classes". */
export function TermsProvider({ terms, children }: { terms: Terms; children: ReactNode }) {
  return <TermsContext value={terms}>{children}</TermsContext>;
}

export function useTerms(): Terms {
  return use(TermsContext);
}

/**
 * Says a phrase template in this institution's words: `say("That {person} was not found.")`.
 * See `phrase` in the vocabulary module for what a template may hold.
 */
export function usePhrase(): (template: string) => string {
  const terms = useTerms();
  return useCallback((template: string) => phrase(template, terms), [terms]);
}
