import { SegmentedControl } from "@repo/ui";

import type { PickupPermissionDto } from "@/lib/domain/gate";

import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { useManagedList } from "@/routes/_components/lists/managed/use-managed-list";
import { RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import type { Page } from "@/lib/lists/paged-list";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { fetchPermissions } from "../../_lib/gate-api";
import { PermissionDetail } from "./permission-detail";
import { PermissionPanel } from "./permission-panel";
import { PermissionsTable } from "./permissions-table";

type Panel = { kind: "new" } | { kind: "one"; id: string } | null;

const PAGE = 100;
const DEFAULT_FILTERS = { q: "", show: "current" };

async function fetchPermissionPage(
  { q, show }: typeof DEFAULT_FILTERS,
  offset: number,
  signal: AbortSignal,
): Promise<Page<PickupPermissionDto>> {
  const page = await fetchPermissions(
    { q, show: show === "all" ? "all" : "current" },
    offset,
    PAGE,
    signal,
  );
  return { items: page.permissions, total: page.total };
}

/**
 * Who may, and who may not, collect each child. The safeguarding half of the gate: the people who
 * answer for a child's safety keep it, and the officer at the gate only reads its result.
 */
export function PermissionsView({
  initial,
  canWrite,
}: {
  initial: { permissions: PickupPermissionDto[]; total: number };
  canWrite: boolean;
}) {
  const terms = useTerms();
  const { list, panel, setPanel, shown, closePanel, items, total, empty } = useManagedList<
    PickupPermissionDto,
    Panel,
    typeof DEFAULT_FILTERS
  >({
    initial: { items: initial.permissions, total: initial.total },
    defaultFilters: DEFAULT_FILTERS,
    fetchPage: fetchPermissionPage,
    failure: "The permissions could not be loaded.",
  });

  const open = shown?.kind === "one" ? items.find((one) => one.id === shown.id) : undefined;
  const all = list.query.show === "all";

  return (
    <RecordListLayout
      actions={
        canWrite ? (
          <NewRecordButton label="Add a permission" onClick={() => setPanel({ kind: "new" })} />
        ) : undefined
      }
      empty={
        empty && !all ? (
          <EmptyList
            title="Nobody is authorised to collect anyone yet"
            description={`Until a ${lower(terms.person.one)} has a permission, anyone who comes to collect them is held for a supervisor. A name on the family record does not count until it is allowed here.`}
            actions={[
              canWrite && { label: "Add a permission", onClick: () => setPanel({ kind: "new" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Who may collect view",
        start: (
          <ViewName
            name={all ? "Including withdrawn" : "In force"}
            count={total.toLocaleString("en-US")}
          />
        ),
        details: (
          <SegmentedControl
            aria-label="Which permissions"
            value={all ? "all" : "current"}
            onValueChange={(next) => list.setFilter("show", next === "all" ? "all" : "current")}
            options={[
              { value: "current", label: "In force" },
              { value: "all", label: "All" },
            ]}
          />
        ),
        end: (
          <RecordSearch
            label="Search permissions"
            value={list.searchText}
            onChange={list.setSearchText}
          />
        ),
      }}
      panel={{
        open: panel !== null,
        label: shown?.kind === "new" ? "Add a permission" : "Permission",
        content:
          shown?.kind === "new" ? (
            <PermissionPanel
              key="new"
              onDone={() => {
                void list.reload();
                closePanel();
              }}
              onClose={closePanel}
            />
          ) : shown?.kind === "one" && open ? (
            <PermissionDetail
              key={`${open.id}-${open.revokedAt ?? "live"}`}
              permission={open}
              canEdit={canWrite}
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
        <ListFallback error={list.error} noMatch="No permissions match this search." />
      ) : (
        <PermissionsTable
          permissions={items}
          total={total}
          pending={list.loading}
          openId={panel?.kind === "one" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "one", id })}
          onEndReached={list.loadMore}
        />
      )}
    </RecordListLayout>
  );
}
