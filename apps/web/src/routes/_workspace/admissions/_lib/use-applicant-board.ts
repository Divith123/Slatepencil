import { useCallback, useEffect, useRef, useState } from "react";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { fetchBoard, fetchStagePage } from "./admissions-api";
import {
  emptyColumn,
  withChanged,
  withMoved,
  withoutRecords,
  withPage,
  type Columns,
} from "./board-state";
import { STAGES } from "./format";
import type { Applicant, ApplicantStage } from "./types";

const blank = (): Columns =>
  Object.fromEntries(STAGES.map((stage) => [stage, emptyColumn()])) as Columns;

/**
 * The applicants as the board shows them: the first cards of every stage, more on request, and the
 * changes the board itself makes. It loads when the board is on screen and again when the search or
 * the class changes. A reply that arrives after the question has changed is dropped.
 */
export function useApplicantBoard({
  active,
  q,
  classId,
}: {
  active: boolean;
  q: string;
  classId: string;
}) {
  const [columns, setColumns] = useState<Columns>(blank);
  const [loaded, setLoaded] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const generation = useRef(0);
  // What the board holds now, for the code that must know it before the next render.
  const now = useRef(columns);
  useEffect(() => {
    now.current = columns;
  });
  const fail = useFailureToast();

  const load = useCallback(() => {
    const mine = ++generation.current;
    setError(null);
    setColumns(
      (before) =>
        Object.fromEntries(
          STAGES.map((stage) => [stage, { ...before[stage], loading: true }]),
        ) as Columns,
    );
    fetchBoard({ q, classId })
      .then((pages) => {
        if (mine !== generation.current) return;
        setColumns(
          Object.fromEntries(
            STAGES.map((stage) => [
              stage,
              { items: pages[stage]?.items ?? [], total: pages[stage]?.total ?? 0, loading: false },
            ]),
          ) as Columns,
        );
        setLoaded(true);
      })
      .catch((failure: unknown) => {
        if (mine !== generation.current) return;
        setColumns(blank());
        setError(failure instanceof Error ? failure.message : "The board could not be loaded.");
      });
  }, [q, classId]);

  useEffect(() => {
    if (active) load();
    else generation.current += 1;
  }, [active, load]);

  const loadMore = useCallback(
    (stage: ApplicantStage) => {
      const mine = generation.current;
      const offset = now.current[stage].items.length;
      setColumns((before) => ({ ...before, [stage]: { ...before[stage], loading: true } }));
      fetchStagePage(stage, { q, classId }, offset)
        .then((page) => {
          if (mine !== generation.current) return;
          setColumns((before) => ({
            ...before,
            [stage]: withPage(before[stage], page.items, page.total),
          }));
        })
        .catch((failure: unknown) => {
          if (mine !== generation.current) return;
          setColumns((before) => ({ ...before, [stage]: { ...before[stage], loading: false } }));
          fail(failure);
        });
    },
    [q, classId, fail],
  );

  /**
   * Moves a card at once and asks the server to agree. If it refuses, the card goes back where it
   * was and the refusal is shown in the server's own words.
   */
  const move = useCallback(
    async (item: Applicant, to: ApplicantStage, ask: () => Promise<Applicant>) => {
      const from = item.stage;
      const generationAtStart = generation.current;
      setColumns((before) => withMoved(before, { ...item, stage: to }, from));
      try {
        const saved = await ask();
        if (generationAtStart === generation.current) {
          setColumns((before) => withChanged(before, saved));
        }
        return saved;
      } catch (failure) {
        if (generationAtStart === generation.current) {
          setColumns((before) => withMoved(before, item, to));
        }
        throw failure;
      }
    },
    [],
  );

  /**
   * A change made elsewhere, such as on the record that is open beside the board, or a move that was
   * settled in a dialog. The card goes to the column its record is now in. A record the board does
   * not hold is a new one, or one beyond the cards loaded, so the board is loaded again.
   */
  const changed = useCallback(
    (applicant: Applicant) => {
      const holder = STAGES.find((stage) =>
        now.current[stage].items.some((item) => item.id === applicant.id),
      );
      if (holder === undefined) {
        load();
        return;
      }
      setColumns((before) => withMoved(before, applicant, holder));
    },
    [load],
  );

  const removed = useCallback((ids: readonly string[]) => {
    setColumns((before) => withoutRecords(before, ids));
  }, []);

  return { columns, loaded, error, reload: load, loadMore, move, changed, removed };
}
