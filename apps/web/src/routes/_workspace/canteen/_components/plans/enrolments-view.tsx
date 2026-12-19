import { useState } from "react";

import { SegmentedControl } from "@repo/ui";

import type { EnrolmentDto } from "@/lib/domain/canteen";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import type { Page } from "@/lib/lists/paged-list";
import { fetchEnrolments } from "../../_lib/canteen-api";
import { EnrolPanel } from "./enrol-panel";
import { EnrolmentPanel } from "./enrolment-panel";
import { EnrolmentsTable } from "./enrolments-table";

type Panel = { kind: "start" } | { kind: "plan"; id: string } | null;

const PAGE = 100;
const DEFAULT_FILTERS = { q: "", state: "" };
const STATES = ["upcoming", "running", "ended", "cancelled"] as const;

async function fetchEnrolmentPage(
  { state }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<EnrolmentDto>> {
  const known = STATES.find((one) => one === state) ?? "";
  const page = await fetchEnrolments({ state: known }, offset, PAGE, signal);
  return { items: page.enrolments, total: page.total };
}

/** The meal plans people have taken, running and to come, with a way to start one. */
export function EnrolmentsView({
  initial,
  today,
  canStart,
  canCancel,
}: {
  initial: { enrolments: EnrolmentDto[]; total: number };
  today: string;
  canStart: boolean;
  canCancel: boolean;
}) {
  const [showing, setShowing] = useState("all");
  const { list, panel, setPanel, shown, closePanel, items, total, empty } = useManagedList<
    EnrolmentDto,
    Panel,
    typeof DEFAULT_FILTERS
  >({
    initial: { items: initial.enrolments, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchEnrolmentPage,
    failure: "The meal plans could not be loaded.",
  });
  const open = shown?.kind === "plan" ? items.find((one) => one.id === shown.id) : undefined;

  return (
    <RecordListLayout
      actions={
        canStart ? (
          <NewRecordButton label="Start a meal plan" onClick={() => setPanel({ kind: "start" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            title="No meal plans taken"
            description="A meal plan pays for one meal a day over a period, from the wallet. Offer plans under Menu, then start one here."
            actions={[
              canStart && {
                label: "Start a meal plan",
                onClick: () => setPanel({ kind: "start" }),
              },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Meal plans view",
        start: <ViewName name="Meal plans" count={total.toLocaleString("en-US")} />,
        details: (
          <SegmentedControl
            aria-label="Which plans"
            value={showing}
            onValueChange={(next) => {
              setShowing(next);
              list.setFilter("state", next === "all" ? "" : next);
            }}
            options={[
              { value: "all", label: "All" },
              { value: "running", label: "Running" },
              { value: "upcoming", label: "To come" },
              { value: "ended", label: "Ended" },
            ]}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "start" ? "Start a meal plan" : "Meal plan",
        content:
          shown?.kind === "start" ? (
            <EnrolPanel
              key="start"
              today={today}
              onDone={() => {
                void list.reload();
                closePanel();
              }}
              onClose={closePanel}
            />
          ) : shown?.kind === "plan" && open ? (
            <EnrolmentPanel
              key={`${open.id}-${open.state}`}
              enrolment={open}
              canCancel={canCancel}
              onChanged={() => {
                void list.reload();
                closePanel();
              }}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No meal plans of that kind." />
      ) : (
        <EnrolmentsTable
          enrolments={items}
          total={total}
          pending={list.loading}
          openId={panel?.kind === "plan" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "plan", id })}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
