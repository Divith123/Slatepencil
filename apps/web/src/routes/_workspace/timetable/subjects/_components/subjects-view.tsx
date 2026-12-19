import { useMemo, useState } from "react";
import { useRouter } from "@/lib/nav";

import { BulkImportMenu } from "@/routes/_components/import/bulk-import-menu";
import { BulkImportPanel } from "@/routes/_components/import/bulk-import-panel";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { useRemoval } from "@/routes/_components/records/use-removal";
import { RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import { useRecordPanel, useRecords } from "@/lib/lists/record-list";
import { removeSubject } from "../../_lib/timetable-api";
import type { Subject } from "../../_lib/types";
import { NewSubjectPanel } from "./new-subject-panel";
import { SubjectPanel } from "./subject-panel";
import { SubjectsTable } from "./subjects-table";
import { lower } from "@/lib/institution/terms";
import { useTerms } from "@/lib/institution/terms-context";

type Panel = { kind: "record"; id: string } | { kind: "new" } | { kind: "import" };

export function SubjectsView({
  initial,
  canEdit,
  canDelete,
}: {
  initial: Subject[];
  canEdit: boolean;
  canDelete: boolean;
}) {
  const terms = useTerms();
  const router = useRouter();
  const records = useRecords(initial);
  const subjects = records.items;
  const [search, setSearch] = useState("");
  const { panel, setPanel, shown, closePanel } = useRecordPanel<Panel>();
  const removal = useRemoval<Subject>({
    remove: (item) => removeSubject(item.id),
    onRemoved: (item) => {
      records.drop(item.id);
      if (panel?.kind === "record" && panel.id === item.id) setPanel(null);
    },
  });

  const visible = useMemo(() => {
    const text = search.trim().toLowerCase();
    return subjects
      .filter((item) => text === "" || `${item.name} ${item.code}`.toLowerCase().includes(text))
      .toSorted((a, b) => a.name.localeCompare(b.name, "en", { sensitivity: "base" }));
  }, [subjects, search]);
  const open = shown?.kind === "record" ? subjects.find((item) => item.id === shown.id) : undefined;

  return (
    <RecordListLayout
      actions={
        canEdit ? (
          <NewRecordButton
            label={`New ${lower(terms.subject.one)}`}
            onClick={() => setPanel({ kind: "new" })}
          />
        ) : undefined
      }
      empty={
        subjects.length === 0 ? (
          <EmptyList
            mascot="scientist"
            title={`No ${lower(terms.subject.many)} yet`}
            description={
              canEdit
                ? `Add what you teach, a few at a time. Lessons are built from them.`
                : `The ${lower(terms.subject.many)} appear here once they have been added.`
            }
            actions={[
              canEdit && {
                label: `Import ${lower(terms.subject.many)} from a spreadsheet`,
                onClick: () => setPanel({ kind: "import" }),
              },
              canEdit && {
                label: `Add ${lower(terms.subject.many)}`,
                onClick: () => setPanel({ kind: "new" }),
              },
            ]}
          />
        ) : undefined
      }
      viewBar={{
        "aria-label": `${terms.subject.many} view`,
        start: <ViewName name={`All ${lower(terms.subject.many)}`} count={subjects.length} />,
        end: (
          <>
            <RecordSearch
              label={`Search ${lower(terms.subject.many)}`}
              value={search}
              onChange={setSearch}
            />
            <BulkImportMenu
              kind="subjects"
              onImport={canEdit ? () => setPanel({ kind: "import" }) : undefined}
            />
          </>
        ),
      }}
      panel={{
        open: panel !== null,
        label:
          shown?.kind === "import"
            ? `Import ${lower(terms.subject.many)}`
            : shown?.kind === "new"
              ? `New ${lower(terms.subject.many)}`
              : terms.subject.one,
        content:
          shown?.kind === "import" ? (
            <BulkImportPanel
              kind="subjects"
              onImported={() => router.refresh()}
              onClose={closePanel}
            />
          ) : shown?.kind === "new" ? (
            <NewSubjectPanel
              onClose={closePanel}
              onCreated={(created) => {
                records.add(created);
                setPanel(
                  created.length === 1 && created[0] ? { kind: "record", id: created[0].id } : null,
                );
              }}
            />
          ) : open ? (
            <SubjectPanel
              key={open.id}
              subject={open}
              canEdit={canEdit}
              canDelete={canDelete}
              onChanged={records.replace}
              onDelete={() => removal.ask(open)}
              onClose={closePanel}
            />
          ) : null,
      }}
      confirm={removal.dialog(
        `Remove ${lower(terms.subject.one)}`,
        (item) =>
          `${item.name} will be removed.${
            item.lessons > 0
              ? ` The ${item.lessons} ${item.lessons === 1 ? "lesson" : "lessons"} that teach it will be removed from the timetables too.`
              : ""
          }`,
      )}
    >
      <SubjectsTable
        subjects={visible}
        openId={panel?.kind === "record" ? panel.id : null}
        onOpen={(id) => setPanel({ kind: "record", id })}
        onAdd={canEdit && search.trim() === "" ? () => setPanel({ kind: "new" }) : undefined}
      />
    </RecordListLayout>
  );
}
