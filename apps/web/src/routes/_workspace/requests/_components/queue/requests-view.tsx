import { useMemo } from "react";
import {
  REQUEST_TYPE_IDS,
  STATUS_LABELS,
  type RequestCountsDto,
  type RequestDto,
  type RequestStatus,
} from "@/lib/domain/requests";
import { IconFilter, IconTag, ViewBarPicker } from "@repo/ui";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { FilterChip, RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { usePhrase } from "@/lib/institution/terms-context";
import { useListCounts } from "@/lib/lists/list-counts";
import { usePagedList } from "@/lib/lists/paged-list";
import { useRecordPanel } from "@/lib/lists/record-list";
import { typeLabel } from "../../_lib/presentation";
import { fetchCounts, fetchQueue, type Queue } from "../../_lib/requests-api";
import { NewRequestPanel } from "./new-request-panel";
import { RequestPanel } from "../request/request-panel";
import { RequestsTable } from "./requests-table";

const DEFAULT_FILTERS = { type: "", status: "" };

const TYPE_OPTIONS = [
  { id: "", label: "Every type" },
  ...REQUEST_TYPE_IDS.map((type) => ({ id: type, label: typeLabel(type) })),
];
const STATUS_OPTIONS = [
  { id: "", label: "Any status" },
  ...(Object.keys(STATUS_LABELS) as RequestStatus[]).map((status) => ({
    id: status,
    label: STATUS_LABELS[status],
  })),
];

const VIEW: Record<Queue, { name: string; empty: { title: string; description: string } }> = {
  "needs-me": {
    name: "Waiting on you",
    empty: {
      title: "Nothing is waiting on you",
      description:
        "Requests of the types you decide land here, with anything someone hands to you. Each one shows when it is due.",
    },
  },
  all: {
    name: "All requests",
    empty: {
      title: "No requests yet",
      description:
        "Leave, certificates, fee queries and complaints raised at the desk or by {parent.many} in the portal appear here.",
    },
  },
  mine: {
    name: "Raised by me",
    empty: {
      title: "You have not raised a request",
      description:
        "Raise one for {a parent} at the desk or on the phone, and follow it here until it is closed.",
    },
  },
};

type Panel = { kind: "new" } | { kind: "request"; id: string } | null;

/** One queue of the desk: the counts that matter, the list, and one request at a time beside it. */
export function RequestsView({
  queue,
  initial,
  counts: initialCounts,
  canWrite,
  canPrepareCertificates,
}: {
  queue: Queue;
  initial: { requests: RequestDto[]; total: number; today: string };
  counts: RequestCountsDto;
  canWrite: boolean;
  canPrepareCertificates: boolean;
}) {
  const fetchPage = useMemo(() => fetchQueue(queue), [queue]);
  const list = usePagedList({
    initial: { items: initial.requests, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage,
    failure: "The requests could not be loaded.",
  });
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(null);
  const { items, total, query } = list;
  const view = VIEW[queue];
  const say = usePhrase();
  const filtered = query.q !== "" || query.type !== "" || query.status !== "";
  const empty = total === 0 && !filtered && !list.loading;

  const { counts, refresh, changed } = useListCounts({
    initial: initialCounts,
    fetchCounts,
    reload: list.reload,
    patch: list.patch,
  });

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton label="New request" onClick={() => setPanel({ kind: "new" })} />
        ) : undefined
      }
      lead={
        <StatStrip
          stats={[
            { label: "Waiting on you", value: String(counts.needsMe) },
            { label: "Due today", value: String(counts.dueToday) },
            { label: "Overdue", value: String(counts.overdue), hint: "Open past their due day" },
            { label: "Escalated", value: String(counts.escalated), hint: "Still open" },
          ]}
        />
      }
      empty={
        empty ? (
          <EmptyList
            mascot="nurse"
            title={say(view.empty.title)}
            description={say(view.empty.description)}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Requests view",
        start: <ViewName name={view.name} count={total.toLocaleString("en-US")} />,
        end: (
          <>
            <RecordSearch
              label="Search requests"
              value={list.searchText}
              onChange={list.setSearchText}
            />
            <ViewBarPicker
              label="Type"
              title="Type"
              icon={<IconTag size="var(--t-icon-size-md)" />}
              options={TYPE_OPTIONS}
              value={query.type}
              active={query.type !== ""}
              onValueChange={(next) => list.setFilter("type", String(next))}
            />
            <ViewBarPicker
              label="Status"
              title="Status"
              icon={<IconFilter size="var(--t-icon-size-md)" />}
              options={STATUS_OPTIONS}
              value={query.status}
              active={query.status !== ""}
              onValueChange={(next) => list.setFilter("status", String(next))}
            />
          </>
        ),
        details:
          query.type !== "" || query.status !== "" ? (
            <>
              {query.type !== "" ? (
                <FilterChip
                  name="Type"
                  label={TYPE_OPTIONS.find((one) => one.id === query.type)?.label ?? query.type}
                  onClear={() => list.setFilter("type", "")}
                />
              ) : null}
              {query.status !== "" ? (
                <FilterChip
                  name="Status"
                  label={STATUS_LABELS[query.status as RequestStatus] ?? query.status}
                  onClear={() => list.setFilter("status", "")}
                />
              ) : null}
            </>
          ) : undefined,
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "new" ? "New request" : "Request",
        content:
          shown?.kind === "new" ? (
            <NewRequestPanel
              key="new"
              onRaised={(raised) => {
                refresh();
                setPanel({ kind: "request", id: raised.id });
              }}
              onClose={closePanel}
            />
          ) : shown?.kind === "request" ? (
            <RequestPanel
              key={shown.id}
              id={shown.id}
              today={initial.today}
              canPrepareCertificates={canPrepareCertificates}
              onChanged={changed}
              onRemoved={() => {
                closePanel();
                refresh();
              }}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No requests match this search." />
      ) : (
        <RequestsTable
          requests={items}
          total={total}
          today={initial.today}
          openId={panel?.kind === "request" ? panel.id : null}
          hasMore={items.length < total}
          pending={list.loading}
          onOpen={(id) => setPanel({ kind: "request", id })}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
