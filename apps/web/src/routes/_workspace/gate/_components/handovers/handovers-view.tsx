import { useCallback, useEffect, useRef, useState } from "react";

import { SegmentedControl } from "@repo/ui";

import type { ReleaseDto } from "@/lib/domain/gate";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { RecordListLayout, ViewName } from "@/routes/_components/records/layout/record-list-layout";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchReleases } from "../../_lib/gate-api";
import { HandoverPanel } from "./handover-panel";
import { HandoversTable } from "./handovers-table";

type Show = "open" | "today";

/**
 * The holds waiting for a supervisor, and everything handed over at the gate today. It opens on
 * the holds, since a child kept waiting is the thing that cannot wait.
 */
export function HandoversView({
  initialHolds,
  initialToday,
  canGate,
  canDecide,
}: {
  initialHolds: ReleaseDto[];
  initialToday: ReleaseDto[];
  canGate: boolean;
  canDecide: boolean;
}) {
  const terms = useTerms();
  const [show, setShow] = useState<Show>("open");
  const [lists, setLists] = useState<Record<Show, ReleaseDto[]>>({
    open: initialHolds,
    today: initialToday,
  });
  const [error, setError] = useState<string | null>(null);
  const [openId, setOpenId] = useState<string | null>(null);
  const turn = useRef(0);

  const load = useCallback(async (which: Show) => {
    const mine = ++turn.current;
    try {
      const found = await fetchReleases(which);
      if (mine === turn.current) {
        setLists((current) => ({ ...current, [which]: found }));
        setError(null);
      }
    } catch (failure) {
      if (mine === turn.current) {
        setError(failure instanceof Error ? failure.message : "The handovers could not be loaded.");
      }
    }
  }, []);

  const first = useRef(true);
  useEffect(() => {
    if (first.current) {
      first.current = false;
      return;
    }
    void load(show);
  }, [show, load]);

  const items = lists[show];
  const open = openId
    ? [...lists.open, ...lists.today].find((one) => one.id === openId)
    : undefined;

  return (
    <RecordListLayout
      empty={
        items.length === 0 && !error ? (
          <EmptyList
            title={show === "open" ? "No holds waiting" : "Nothing handed over today"}
            description={
              show === "open"
                ? "When a release is not clearly in order it waits here for a supervisor."
                : `Each ${lower(terms.person.one)} handed over at the gate today shows here.`
            }
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Handovers view",
        start: (
          <ViewName
            name={show === "open" ? "Waiting for a supervisor" : "Today"}
            count={items.length.toLocaleString("en-US")}
          />
        ),
        details: (
          <SegmentedControl
            aria-label="Which handovers"
            value={show}
            onValueChange={(next) => {
              setShow(next === "today" ? "today" : "open");
              setOpenId(null);
            }}
            options={[
              { value: "open", label: "Holds" },
              { value: "today", label: "Today" },
            ]}
          />
        ),
      }}
      panel={{
        open: open !== undefined,
        label: "Handover",
        content: open ? (
          <HandoverPanel
            key={`${open.id}-${open.outcome}-${open.returnedAt ?? ""}`}
            release={open}
            canGate={canGate}
            canDecide={canDecide}
            onChanged={() => {
              setOpenId(null);
              void load("open");
              void load("today");
            }}
            onClose={() => setOpenId(null)}
          />
        ) : null,
      }}
    >
      {error ? (
        <ListFallback error={error} noMatch="" />
      ) : (
        <HandoversTable releases={items} openId={openId} onOpen={setOpenId} />
      )}
    </RecordListLayout>
  );
}
