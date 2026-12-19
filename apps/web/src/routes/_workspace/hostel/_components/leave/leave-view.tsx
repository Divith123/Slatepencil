import type { LeaveDto, LeaveStatus } from "@/lib/domain/hostel";

import { OptionSelect } from "@/routes/_components/forms/fields/option-select";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import type { Page } from "@/lib/lists/paged-list";
import { fetchLeaves } from "../../_lib/hostel-api";
import { LeavePanel } from "./leave-panel";
import { leaveStatusLabel } from "./leave-status-tag";
import { LeavesTable } from "./leaves-table";
import { NewLeavePanel } from "./new-leave-panel";

type Panel = { kind: "new" } | { kind: "leave"; id: string } | null;

const PAGE = 100;
const DEFAULT_FILTERS = { q: "", status: "" };
const STATUSES: LeaveStatus[] = ["requested", "approved", "rejected", "cancelled"];

async function fetchLeavePage(
  { status }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<LeaveDto>> {
  const page = await fetchLeaves(
    { status: STATUSES.find((one) => one === status) },
    offset,
    PAGE,
    signal,
  );
  return { items: page.leaves, total: page.total };
}

/** Leave: who asked to sleep away and when, what waits for a decision, and what was decided. */
export function LeaveView({
  initial,
  canWrite,
}: {
  initial: { leaves: LeaveDto[]; total: number };
  canWrite: boolean;
}) {
  const { list, panel, setPanel, shown, closePanel, items, total, empty } = useManagedList<
    LeaveDto,
    Panel,
    typeof DEFAULT_FILTERS
  >({
    initial: { items: initial.leaves, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchLeavePage,
    failure: "The leaves could not be loaded.",
  });

  const open = shown?.kind === "leave" ? items.find((one) => one.id === shown.id) : undefined;
  const waiting = items.filter((one) => one.status === "requested").length;

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton label="Ask for leave" onClick={() => setPanel({ kind: "new" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            title="No leave asked for"
            description="When a resident is to sleep away, ask for the leave here so they are not counted as missing on the roll."
            actions={[
              canWrite && { label: "Ask for leave", onClick: () => setPanel({ kind: "new" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Leave view",
        start: (
          <ViewName
            name={
              list.query.status === ""
                ? "All leave"
                : leaveStatusLabel(list.query.status as LeaveStatus)
            }
            count={
              list.query.status === "" && waiting > 0
                ? `${total.toLocaleString("en-US")}, ${waiting} waiting`
                : total.toLocaleString("en-US")
            }
          />
        ),
        details: (
          <OptionSelect
            size="sm"
            label="Status"
            value={list.query.status === "" ? null : list.query.status}
            noneLabel="Any status"
            options={STATUSES.map((one) => ({ value: one, label: leaveStatusLabel(one) }))}
            onChange={(next) => list.setFilter("status", next ?? "")}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "new" ? "Ask for leave" : "Leave",
        content:
          shown?.kind === "new" ? (
            <NewLeavePanel
              key="new"
              onDone={() => {
                void list.reload();
                closePanel();
              }}
              onClose={closePanel}
            />
          ) : shown?.kind === "leave" && open ? (
            <LeavePanel
              key={`${open.id}-${open.status}`}
              leave={open}
              canEdit={canWrite}
              onChanged={() => void list.reload()}
              onClose={closePanel}
            />
          ) : null,
      }}
    >
      {items.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No leave matches this filter." />
      ) : (
        <LeavesTable
          leaves={items}
          total={total}
          pending={list.loading}
          openId={panel?.kind === "leave" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "leave", id })}
        />
      )}
    </RecordListLayout>
  );
}
