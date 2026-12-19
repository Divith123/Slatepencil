import { useState } from "react";
import { useRouter } from "@/lib/nav";

import { useToast } from "@repo/ui";

import { useFailureToast } from "@/lib/ui/failure-toast";
import { BulkImportPanel } from "@/routes/_components/import/bulk-import-panel";
import { kindDefinition, templateRows } from "@/routes/_components/import/kinds/kinds";
import { downloadSheet, sheetBaseNameOf } from "@/routes/_components/import/sheets/spreadsheet";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useRecordPanel, useSelection } from "@/lib/lists/record-list";
import { createClasses, deleteClasses } from "../_lib/classes-api";
import { suggestName } from "../_lib/plan";
import { stageChoices } from "../_lib/stages";
import { ClassPanel } from "./class-panel";
import { ClassesTable, type ClassGroup } from "./classes-table";
import { SetupPanel } from "./setup-panel";
import {
  FilterButton,
  FilterChip,
  OptionsButton,
  SortButton,
  type SortMode,
} from "./view-controls";
import type { Terms } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";
import { lower } from "@/lib/institution/terms";
import { useBusy } from "@/lib/ui/busy";
import type { SchoolClass } from "@/lib/directory/classes";
import type { Member } from "@/lib/directory/members";

type Panel =
  { kind: "record"; id: string; justAdded: boolean } | { kind: "setup" } | { kind: "import" };

const compareNames = (a: string, b: string) =>
  a.localeCompare(b, "en", { numeric: true, sensitivity: "base" });

function sortClasses(items: SchoolClass[], mode: SortMode): SchoolClass[] {
  if (mode === "name-asc") return items.toSorted((a, b) => compareNames(a.name, b.name));
  if (mode === "name-desc") return items.toSorted((a, b) => compareNames(b.name, a.name));
  return items.toSorted((a, b) => a.position - b.position);
}

function groupByStage(items: SchoolClass[], terms: Terms): ClassGroup[] {
  const groups: ClassGroup[] = stageChoices(terms).map((stage) => ({
    key: stage.id,
    stage,
    items: items.filter((item) => item.stage === stage.id),
  }));
  groups.push({ key: "none", stage: null, items: items.filter((item) => !item.stage) });
  return groups.filter((group) => group.items.length > 0);
}

export function ClassesView({
  initial,
  members,
  canManage,
  initialOpenId,
}: {
  initial: SchoolClass[];
  members: Member[];
  canManage: boolean;
  initialOpenId?: string;
}) {
  const terms = useTerms();
  const router = useRouter();
  const { enqueueToast } = useToast();

  const [classes, setClasses] = useState(initial);
  const [seen, setSeen] = useState(initial);
  const { panel, setPanel, shown } = useRecordPanel<Panel>(
    initialOpenId && initial.some((item) => item.id === initialOpenId)
      ? { kind: "record", id: initialOpenId, justAdded: false }
      : null,
  );
  const selection = useSelection();
  const selected = selection.selected;
  const [stages, setStages] = useState<string[]>([]);
  const [sort, setSort] = useState<SortMode>("order");
  const [grouped, setGrouped] = useState<boolean | null>(null);
  const [collapsed, setCollapsed] = useState<ReadonlySet<string>>(new Set());
  const [confirmingDelete, setConfirmingDelete] = useState<string[] | null>(null);
  const [busy, runBusy] = useBusy();

  // A refresh from the server replaces the list; edits in between show from the replies.
  if (initial !== seen) {
    setSeen(initial);
    setClasses(initial);
  }
  const hasStages = classes.some((item) => item.stage !== null);
  // Stages of schooling mean nothing to a programme or a course, unless some were set before.
  const staged = terms.hasStages || hasStages;
  const isGrouped = staged && (grouped ?? hasStages);
  const filtered =
    stages.length > 0
      ? classes.filter((item) => item.stage && stages.includes(item.stage))
      : classes;
  const visible = sortClasses(filtered, sort);
  const groups: ClassGroup[] = isGrouped
    ? groupByStage(visible, terms)
    : [{ key: "all", stage: null, items: visible }];
  const visibleIds = visible.map((item) => item.id);
  const selectedVisible = visibleIds.filter((id) => selected.has(id));
  const openItem =
    shown?.kind === "record" ? classes.find((item) => item.id === shown.id) : undefined;

  function upsert(next: SchoolClass) {
    setClasses((current) =>
      current.some((item) => item.id === next.id)
        ? current.map((item) => (item.id === next.id ? next : item))
        : [...current, next],
    );
    router.refresh();
  }

  const fail = useFailureToast();

  async function addClass() {
    try {
      const { created } = await createClasses(
        [
          {
            name: suggestName(
              classes.toSorted((a, b) => a.position - b.position).map((item) => item.name),
              lower(terms.group.one),
            ),
          },
        ],
        "",
      );
      const [first] = created;
      if (first) {
        upsert(first);
        setPanel({ kind: "record", id: first.id, justAdded: true });
      }
    } catch (failure) {
      fail(failure);
    }
  }

  async function removeConfirmed(ids: string[]) {
    await runBusy(async () => {
      try {
        await deleteClasses(ids);
        setClasses((current) => current.filter((item) => !ids.includes(item.id)));
        selection.remove(ids);
        if (panel?.kind === "record" && ids.includes(panel.id)) setPanel(null);
        enqueueToast({
          variant: "success",
          children:
            ids.length === 1
              ? `${terms.group.one} deleted`
              : `${ids.length} ${lower(terms.group.many)} deleted`,
          duration: 2000,
        });
        setConfirmingDelete(null);
        router.refresh();
      } catch (failure) {
        fail(failure);
      }
    });
  }

  const firstDeleteName = classes.find((item) => item.id === confirmingDelete?.[0])?.name;
  const deleteStudentCount = classes
    .filter((item) => confirmingDelete?.includes(item.id))
    .reduce((sum, item) => sum + item.studentCount, 0);
  // Students are kept when their class goes; they just have no class until moved.
  const studentNote =
    deleteStudentCount > 0
      ? ` The ${deleteStudentCount} ${deleteStudentCount === 1 ? lower(terms.person.one) : lower(terms.person.many)} in ${
          confirmingDelete?.length === 1 ? "it stay" : "them stay"
        } but will have no ${lower(terms.group.one)}.`
      : "";

  const deleteFeeCount = classes
    .filter((item) => confirmingDelete?.includes(item.id))
    .reduce((sum, item) => sum + item.feeCount, 0);
  // The fee lines of a class go with it; charges already raised are on the students and stay.
  const feeNote =
    deleteFeeCount > 0
      ? ` The ${deleteFeeCount} ${deleteFeeCount === 1 ? "fee" : "fees"} set for ${
          confirmingDelete?.length === 1 ? "it" : "them"
        } will be removed from the fee structure; charges already raised stay.`
      : "";

  const panelOpen = panel !== null;

  return (
    <RecordListLayout
      actions={
        canManage ? (
          <NewRecordButton
            label={`New ${lower(terms.group.one)}`}
            onClick={() => void addClass()}
          />
        ) : undefined
      }
      empty={
        classes.length === 0 ? (
          <EmptyList
            mascot="builder"
            title={`Add your first ${lower(terms.group.one)}`}
            description={
              canManage
                ? terms.hasStages
                  ? `Choose the stages you teach, or add ${lower(terms.group.many)} one by one.`
                  : `Add your ${lower(terms.group.many)} one by one${terms.groupExample ? `, ${terms.groupExample}` : ""}.`
                : `An administrator adds the ${lower(terms.group.many)}.`
            }
            actions={[
              canManage &&
                terms.hasStages && {
                  label: `Set up ${lower(terms.group.many)}`,
                  onClick: () => setPanel({ kind: "setup" }),
                },
              canManage && {
                label: `Import ${lower(terms.group.many)}`,
                onClick: () => setPanel({ kind: "import" }),
              },
              canManage && {
                label: terms.hasStages ? "Add one" : `Add a ${lower(terms.group.one)}`,
                onClick: () => void addClass(),
              },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${terms.group.many} view`,
        start: (
          <ViewName
            name={`All ${lower(terms.group.many)}`}
            count={stages.length > 0 ? `${visible.length} of ${classes.length}` : classes.length}
          />
        ),
        end: (
          <>
            {staged ? <FilterButton stages={stages} onChange={setStages} /> : null}
            <SortButton value={sort} onChange={setSort} />
            <OptionsButton
              grouped={staged ? isGrouped : null}
              onGroupedChange={setGrouped}
              onSetup={canManage && terms.hasStages ? () => setPanel({ kind: "setup" }) : undefined}
              onImport={canManage ? () => setPanel({ kind: "import" }) : undefined}
              onTemplate={(format) => {
                const definition = kindDefinition("classes", terms);
                void downloadSheet(
                  format,
                  sheetBaseNameOf(definition.templateFile),
                  templateRows(definition),
                );
              }}
            />
          </>
        ),
        details:
          stages.length > 0 ? (
            <FilterChip stages={stages} onClear={() => setStages([])} />
          ) : undefined,
      }}
      selection={{
        count: selectedVisible.length,
        label: `Selected ${lower(terms.group.many)}`,
        onDelete: canManage ? () => setConfirmingDelete(selectedVisible) : undefined,
        onClear: selection.clear,
      }}
      panel={{
        open: panelOpen,
        label:
          shown?.kind === "import"
            ? `Import ${lower(terms.group.many)}`
            : shown?.kind === "setup"
              ? `Set up ${lower(terms.group.many)}`
              : terms.group.one,
        content:
          shown?.kind === "import" ? (
            <BulkImportPanel
              kind="classes"
              onImported={() => router.refresh()}
              onClose={() => setPanel(null)}
            />
          ) : shown?.kind === "setup" ? (
            <SetupPanel
              onClose={() => setPanel(null)}
              onCreated={(created) => {
                setClasses((current) => [...current, ...created]);
                setPanel(null);
                router.refresh();
              }}
            />
          ) : shown?.kind === "record" && openItem ? (
            <ClassPanel
              item={openItem}
              showStage={staged}
              members={members}
              canManage={canManage}
              justAdded={shown.justAdded}
              onChange={upsert}
              onDelete={() => setConfirmingDelete([openItem.id])}
              onClose={() => setPanel(null)}
            />
          ) : null,
      }}
      confirm={{
        open: confirmingDelete !== null,
        title:
          confirmingDelete?.length === 1
            ? `Delete ${lower(terms.group.one)}`
            : `Delete ${lower(terms.group.many)}`,
        body:
          confirmingDelete?.length === 1
            ? `${firstDeleteName ?? `This ${lower(terms.group.one)}`} and its ${lower(terms.section.many)} will be deleted.${studentNote}${feeNote}`
            : `${confirmingDelete?.length ?? 0} ${lower(terms.group.many)} and their ${lower(terms.section.many)} will be deleted.${studentNote}${feeNote}`,
        confirmLabel: "Delete",
        tone: "danger",
        busy,
        onCancel: () => setConfirmingDelete(null),
        onConfirm: () => confirmingDelete && void removeConfirmed(confirmingDelete),
      }}
    >
      {visible.length === 0 ? (
        <ListMessage>{`No ${lower(terms.group.many)} match this filter.`}</ListMessage>
      ) : (
        <ClassesTable
          showStage={staged}
          groups={groups}
          grouped={isGrouped}
          selection={selection.of(visibleIds)}
          openId={panel?.kind === "record" ? panel.id : null}
          collapsed={collapsed}
          onOpen={(id) => setPanel({ kind: "record", id, justAdded: false })}
          onAdd={canManage ? () => void addClass() : undefined}
          onCollapsedChange={(key, next) =>
            setCollapsed((current) => {
              const copy = new Set(current);
              if (next) copy.add(key);
              else copy.delete(key);
              return copy;
            })
          }
        />
      )}
    </RecordListLayout>
  );
}
