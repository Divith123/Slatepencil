import { useRouter } from "@/lib/nav";
import { useMemo, useState } from "react";

import type { BlueprintDto } from "@/lib/domain/questions";
import { IconFilter, ViewBarPicker } from "@repo/ui";

import { DataGrid } from "@/routes/_components/data-grid/data-grid";
import { EmptyList } from "@/routes/_components/lists/states/empty-list";
import { ListMessage } from "@/routes/_components/lists/states/list-message";
import { StatStrip } from "@/routes/_components/lists/controls/stat-strip";
import { FilterChip, RecordSearch } from "@/routes/_components/lists/controls/view-filters";
import {
  NewRecordButton,
  RecordListLayout,
  ViewName,
} from "@/routes/_components/records/layout/record-list-layout";
import { usePhrase } from "@/lib/institution/terms-context";
import { useRecordPanel } from "@/lib/lists/record-list";
import { BLUEPRINT_STATUS } from "../../_lib/format";
import type { SubjectChoice } from "../../_lib/types";
import { cannotBeDrawn, useBlueprintColumns } from "./blueprint-columns";
import { NewBlueprintPanel } from "./new-blueprint-panel";
import { SubjectChip, SubjectPicker } from "../subject-controls";

const STATES = [
  { id: "", label: "Every blueprint" },
  ...(["draft", "approved", "retired"] as const).map((id) => ({
    id,
    label: BLUEPRINT_STATUS[id].label,
  })),
];

const ICON = "var(--t-icon-size-md)";

/** The blueprints papers are drawn by: which are approved, which are waiting for a second person, which are short of questions. */
export function BlueprintsView({
  blueprints,
  subjects,
  canEdit,
}: {
  blueprints: BlueprintDto[];
  subjects: SubjectChoice[];
  canEdit: boolean;
}) {
  const router = useRouter();
  const say = usePhrase();
  const columns = useBlueprintColumns();
  const { panel, setPanel, shown, closePanel } = useRecordPanel<"new">(null);
  const [search, setSearch] = useState("");
  const [state, setState] = useState("");
  const [subjectId, setSubjectId] = useState("");

  const rows = useMemo(() => {
    const words = search.trim().toLowerCase();
    return blueprints.filter(
      (one) =>
        (state === "" || one.status === state) &&
        (subjectId === "" || one.subjectId === subjectId) &&
        (words === "" || one.name.toLowerCase().includes(words)),
    );
  }, [blueprints, search, state, subjectId]);

  const narrowed = search.trim() !== "" || state !== "" || subjectId !== "";
  const ready = blueprints.filter((one) => one.status === "approved" && one.drawable).length;
  const waiting = blueprints.filter((one) => one.status === "draft").length;
  const short = blueprints.filter(cannotBeDrawn).length;

  return (
    <RecordListLayout
      actions={
        canEdit && subjects.length > 0 ? (
          <NewRecordButton label="New blueprint" onClick={() => setPanel("new")} />
        ) : undefined
      }
      empty={
        blueprints.length === 0 ? (
          subjects.length === 0 ? (
            <EmptyList
              mascot="scientist"
              title={say("Add {a subject} first")}
              description={say(
                "A blueprint belongs to {a subject}, and draws from the questions written for it.",
              )}
              actions={[{ label: say("Add {a subject}"), href: "/timetable/subjects" }]}
            />
          ) : (
            <EmptyList
              mascot="ballerina"
              title="No blueprints yet"
              description={
                canEdit
                  ? "A blueprint says how many questions a paper takes, by tag and level. Once a second person approves it, you can draw papers from it."
                  : "Blueprints appear here once they are written."
              }
              actions={[canEdit && { label: "Write a blueprint", onClick: () => setPanel("new") }]}
            />
          )
        ) : undefined
      }
      lead={
        <StatStrip
          stats={[
            {
              label: "Ready to draw",
              value: String(ready),
              hint: "Approved, and the bank can meet it",
            },
            { label: "Waiting for approval", value: String(waiting), hint: "Drafts" },
            {
              label: "Short of questions",
              value: String(short),
              hint: "The bank cannot meet every rule",
            },
          ]}
        />
      }
      viewBar={{
        "aria-label": "Blueprints view",
        start: <ViewName name="Blueprints" count={rows.length.toLocaleString("en-US")} />,
        end: (
          <>
            <RecordSearch label="Search blueprints" value={search} onChange={setSearch} />
            <ViewBarPicker
              label="State"
              title="State"
              icon={<IconFilter size={ICON} />}
              options={STATES}
              value={state}
              active={state !== ""}
              onValueChange={(next) => setState(String(next))}
            />
            <SubjectPicker subjects={subjects} value={subjectId} onChange={setSubjectId} />
          </>
        ),
        details: narrowed ? (
          <>
            {state !== "" ? (
              <FilterChip
                name="State"
                label={STATES.find((one) => one.id === state)?.label ?? state}
                onClear={() => setState("")}
              />
            ) : null}
            {subjectId !== "" ? (
              <SubjectChip subjects={subjects} value={subjectId} onClear={() => setSubjectId("")} />
            ) : null}
          </>
        ) : undefined,
      }}
      panel={{
        open: panel !== null,
        label: "New blueprint",
        content:
          shown === "new" ? (
            <NewBlueprintPanel
              subjects={subjects}
              initialSubjectId={subjectId || undefined}
              onClose={closePanel}
              onCreated={(created) => router.push(`/questions/blueprints/${created.id}?tab=rules`)}
            />
          ) : null,
      }}
    >
      {rows.length === 0 ? (
        <ListMessage>No blueprints match these filters.</ListMessage>
      ) : (
        <DataGrid
          label="Blueprints"
          storageKey="question-blueprints"
          columns={columns}
          rows={rows}
          rowName={(row) => row.name}
          onOpen={(id) => router.push(`/questions/blueprints/${id}`)}
          total={rows.length}
          noun={rows.length === 1 ? "blueprint" : "blueprints"}
          onAdd={canEdit && subjects.length > 0 ? () => setPanel("new") : undefined}
        />
      )}
    </RecordListLayout>
  );
}
