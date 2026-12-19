import { useEffect, useState } from "react";

import { fetchOverview } from "./report-cards-api";
import type { ReportCardsOverview, Scope } from "./types";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";

/**
 * A group's report cards, read again whenever the group, year or term changes. A reply that
 * arrives after the question has changed is dropped. `set` replaces what was read, for the screen
 * that edits remarks in place.
 */
export function useOverview(
  initial: { classId: string; scope: Scope; overview: ReportCardsOverview | null },
  classId: string,
  scope: Scope,
) {
  const terms = useTerms();
  const key = `${classId}|${scope.yearId}|${scope.termId}`;
  const first = `${initial.classId}|${initial.scope.yearId}|${initial.scope.termId}`;
  const [state, setState] = useState<{
    key: string;
    overview: ReportCardsOverview | null;
    error: string | null;
  }>({
    key: first,
    overview: initial.overview,
    error: null,
  });

  useEffect(() => {
    if (state.key === key) return;
    if (!classId) return;
    const controller = new AbortController();
    fetchOverview(classId, scope, controller.signal)
      .then((overview) => setState({ key, overview, error: null }))
      .catch((failure: unknown) => {
        if (controller.signal.aborted) return;
        setState({
          key,
          overview: null,
          error:
            failure instanceof Error
              ? failure.message
              : `The ${lower(terms.reportCard.many)} could not be loaded.`,
        });
      });
    return () => controller.abort();
  }, [key, state.key, classId, scope, terms.reportCard.many]);

  return {
    overview: state.overview,
    error: state.error,
    loading: state.key !== key,
    set: (overview: ReportCardsOverview) => setState((previous) => ({ ...previous, overview })),
  };
}
