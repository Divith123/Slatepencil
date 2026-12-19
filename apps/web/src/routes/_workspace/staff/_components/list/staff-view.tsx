import { useMemo } from "react";
import { useRouter } from "@/lib/nav";

import { IconFilter, ViewBarPicker, useToast } from "@repo/ui";

import { SortPicker } from "@/routes/_components/data-grid/view/sort-picker";
import { sortOptions } from "@/routes/_components/data-grid/grid-types";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ImportOptionsButton } from "@/routes/_components/import/import-options-button";
import { downloadSheet } from "@/routes/_components/import/sheets/spreadsheet";
import { ListFallback } from "@/routes/_components/lists/states/list-message";
import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { useListRemoval } from "@/routes/_components/lists/managed/use-list-removal";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { FilterChip, RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import { useRecordPanel, useSelection } from "@/lib/lists/record-list";
import { useTerms } from "@/lib/institution/terms-context";
import { CATEGORIES, STATUSES, STATUS_LABELS, categoryLabel } from "../../_lib/format";
import { staffTemplateRows } from "../../_lib/import/template";
import { deleteStaff, type Created } from "../../_lib/staff-api";
import { type InviteRole, type StaffMember } from "../../_lib/types";
import { useStaffList } from "../../_lib/use-staff-list";
import { StaffImportPanel } from "./import-panel";
import { NewStaffPanel } from "./new-staff-panel";
import { StaffPanel } from "../record/staff-panel";
import { useStaffColumns } from "./staff-columns";
import { fullName } from "@/routes/_components/data-grid/columns/person-name";

type Panel = { kind: "record"; id: string } | { kind: "new" } | { kind: "import" };

const words = (list: string) => (list === "" ? [] : list.split(","));

export function StaffView({
  initial,
  roles,
  canEdit,
  canDelete,
  canInvite,
  initialOpenId,
}: {
  initial: { staff: StaffMember[]; total: number };
  roles: readonly InviteRole[];
  canEdit: boolean;
  canDelete: boolean;
  canInvite: boolean;
  initialOpenId?: string;
}) {
  const terms = useTerms();
  const router = useRouter();
  const { enqueueToast } = useToast();
  const list = useStaffList(initial);
  const selection = useSelection();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>(
    initialOpenId ? { kind: "record", id: initialOpenId } : null,
  );

  const { staff, total, query } = list;
  const columns = useStaffColumns(canEdit, list.patch);
  const sorts = useMemo(
    () => [...sortOptions(columns), { id: "recent", label: "Recently added" }],
    [columns],
  );
  const filtered = query.q !== "" || query.category !== "" || query.status !== "";
  const picked = selection.of(staff.map((member) => member.id));
  const empty = total === 0 && !filtered && !list.loading;

  // One Filter button for both questions; what is ticked under each narrows the list.
  const ticked = [
    ...words(query.category).map((id) => `category:${id}`),
    ...words(query.status).map((id) => `status:${id}`),
  ];
  const tick = (next: string[]) => {
    const part = (kind: string) =>
      next
        .filter((id) => id.startsWith(`${kind}:`))
        .map((id) => id.slice(kind.length + 1))
        .join(",");
    list.setFilter("category", part("category"));
    list.setFilter("status", part("status"));
  };

  const removal = useListRemoval({
    remove: deleteStaff,
    onRemoved: (ids) => {
      list.remove(ids);
      selection.remove(ids);
      if (panel?.kind === "record" && ids.includes(panel.id)) setPanel(null);
    },
    success: (count) => (count === 1 ? "Staff member deleted" : `${count} staff deleted`),
  });
  const deleteTarget = staff.find((member) => member.id === removal.asking?.[0]);

  function created({ staff: member, invited, inviteError }: Created) {
    void list.reload();
    router.refresh();
    setPanel({ kind: "record", id: member.id });
    if (invited) {
      enqueueToast({
        variant: "success",
        children: `${fullName(member)} added. Invitation sent to ${member.email}`,
        duration: 4000,
      });
    } else if (inviteError) {
      enqueueToast({
        variant: "error",
        children: `${fullName(member)} was added, but the invitation could not be sent: ${inviteError}`,
        duration: 6000,
      });
    }
  }

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton label="New staff member" onClick={() => setPanel({ kind: "new" })} />
        ) : undefined
      }
      empty={
        empty ? (
          <EmptyList
            mascot="beard"
            title="No staff yet"
            description={
              canEdit
                ? `Add ${terms.staff.many.toLowerCase()} and everyone else who works here, and invite them to sign in.`
                : "Staff appear here once they are added."
            }
            actions={[
              canEdit && {
                label: "Import from a spreadsheet",
                onClick: () => setPanel({ kind: "import" }),
              },
              canEdit && { label: "Add a staff member", onClick: () => setPanel({ kind: "new" }) },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": "Staff view",
        start: <ViewName name="All staff" count={total.toLocaleString("en-US")} />,
        end: (
          <>
            <RecordSearch
              label="Search staff"
              value={list.searchText}
              onChange={list.setSearchText}
            />
            <ViewBarPicker
              multiple
              label="Filter"
              title="Filter"
              icon={<IconFilter size="var(--t-icon-size-md)" />}
              options={[
                ...CATEGORIES.map((id) => ({
                  id: `category:${id}`,
                  label: `Type: ${categoryLabel(id, terms)}`,
                })),
                ...STATUSES.map((id) => ({
                  id: `status:${id}`,
                  label: `Status: ${STATUS_LABELS[id]}`,
                })),
              ]}
              value={ticked}
              active={ticked.length > 0}
              onValueChange={tick}
            />
            <SortPicker
              options={sorts}
              value={query.sort}
              defaultValue="name"
              onChange={(sort) => list.setFilter("sort", sort)}
            />
            <ImportOptionsButton
              many="staff"
              onImport={canEdit ? () => setPanel({ kind: "import" }) : undefined}
              onTemplate={(format) =>
                void downloadSheet(format, "staff-template", staffTemplateRows(terms))
              }
            />
          </>
        ),
        details:
          query.category !== "" || query.status !== "" ? (
            <>
              {query.category !== "" ? (
                <FilterChip
                  name="Type"
                  label={words(query.category)
                    .map((id) => categoryLabel(id as (typeof CATEGORIES)[number], terms))
                    .join(", ")}
                  onClear={() => list.setFilter("category", "")}
                />
              ) : null}
              {query.status !== "" ? (
                <FilterChip
                  name="Status"
                  label={words(query.status)
                    .map((id) => STATUS_LABELS[id as (typeof STATUSES)[number]])
                    .join(", ")}
                  onClear={() => list.setFilter("status", "")}
                />
              ) : null}
            </>
          ) : undefined,
      }}
      selection={{
        count: picked.chosen.length,
        label: "Selected staff",
        onDelete: canDelete ? () => removal.ask(picked.chosen) : undefined,
        onClear: selection.clear,
      }}
      panel={{
        open: panel !== null,
        label:
          shown?.kind === "import"
            ? "Import staff"
            : shown?.kind === "new"
              ? "New staff member"
              : "Staff member",
        content:
          shown?.kind === "import" ? (
            <StaffImportPanel
              onImported={() => {
                void list.reload();
                router.refresh();
              }}
              onClose={closePanel}
            />
          ) : shown?.kind === "new" ? (
            <NewStaffPanel
              roles={roles}
              canInvite={canInvite}
              onCreated={created}
              onClose={closePanel}
            />
          ) : shown?.kind === "record" ? (
            <StaffPanel
              key={shown.id}
              staffId={shown.id}
              roles={roles}
              canEdit={canEdit}
              canDelete={canDelete}
              canInvite={canInvite}
              onChanged={list.patch}
              onDelete={() => removal.ask([shown.id])}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        removal.asking?.length === 1 ? "Delete staff member" : "Delete staff",
        removal.asking?.length === 1
          ? `${deleteTarget ? fullName(deleteTarget) : "This staff member"} will be deleted, with their notes, tasks, files and meetings. If they can sign in, they no longer will.`
          : `${removal.asking?.length ?? 0} staff will be deleted, with their notes, tasks, files and meetings. Anyone among them who can sign in no longer will.`,
      )}
    >
      {staff.length === 0 && !list.loading ? (
        <ListFallback error={list.error} noMatch="No staff match this search." />
      ) : (
        <DataGrid
          label="Staff"
          storageKey="staff"
          columns={columns}
          rows={staff}
          rowName={fullName}
          selection={canDelete ? picked : undefined}
          selectLabel="Select all staff"
          openId={panel?.kind === "record" ? panel.id : null}
          onOpen={(id) => setPanel({ kind: "record", id })}
          sort={query.sort}
          defaultSort="name"
          onSortChange={(sort) => list.setFilter("sort", sort)}
          total={total}
          noun="staff"
          hasMore={staff.length < total}
          pending={list.loading}
          onEndReached={list.loadMore}
          onAdd={canEdit ? () => setPanel({ kind: "new" }) : undefined}
        />
      )}
    </RecordListLayout>
  );
}
